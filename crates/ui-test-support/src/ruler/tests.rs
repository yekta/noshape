//! What the ruler leaves out, and that the same fault in plain sight is still a fault.

use super::*;
use gpui::{ContentMask, Edges, white};

const FIELD: [f32; 4] = [8., 40., 284., 32.];

fn at([x, y, w, h]: [f32; 4]) -> Bounds<Pixels> {
    Bounds { origin: point(px(x), px(y)), size: size(px(w), px(h)) }
}

/// A filled box, `order` over what is behind it.
fn shape(order: u32, place: [f32; 4], corner: f32) -> Quad {
    let bounds = at(place).map(|v| ScaledPixels(f32::from(v)));
    let grey = gpui::hsla(0., 0., 1. - order as f32 / 20., 1.);
    Quad { order, bounds, content_mask: ContentMask { bounds }, background: grey.into(), corner_radii: Corners::all(ScaledPixels(corner)), ..Default::default() }
}

/// A row with a line at its foot, of which only `seen` px are painted in this piece.
fn lined(place: [f32; 4], seen: f32) -> Quad {
    let [x, y, w, _] = place;
    let mut row = shape(2, place, 0.);
    (row.background, row.border_color) = (gpui::transparent_black().into(), gpui::black());
    row.border_widths = Edges { bottom: ScaledPixels(1.), ..Default::default() };
    row.content_mask.bounds = at([x, y, w, seen]).map(|v| ScaledPixels(f32::from(v)));
    row
}

fn text(text: &str, place: [f32; 4]) -> PaintedItem {
    PaintedItem::Text { text: text.into(), bounds: at(place), seen: at([0., 0., 300., 400.]) }
}

fn card() -> Quad {
    let mut card = shape(0, [0., 0., 300., 400.], 12.);
    card.background = white().into();
    card
}

fn on_card(items: Vec<PaintedItem>) -> Vec<PaintedItem> {
    std::iter::once(PaintedItem::Quad(card())).chain(items).collect()
}

fn ruler() -> Ruler {
    Ruler::new([(20., 4.), (28., 6.), (32., 6.), (40., 8.), (48., 8.)], 2., 4., [px(11.), px(7.)])
}

/// The names too close under a field at 40..72, for one whose letters begin at `top`; `list` is a scrolled list's top.
fn names(top: f32, list: Option<f32>, cut: bool) -> usize {
    let mut ruler = ruler();
    let mut areas = vec![("form-label-depth".to_string(), at([12., top, 100., 16.]))];
    if cut {
        areas.push(("cut-form-label-depth".into(), at([12., top, 100., 16.])));
    }
    let hidden: Vec<_> = list.map(|y| (at([0., y, 300., 400. - y]), px(200.))).into_iter().collect();
    ruler.measure_names(&[card(), shape(1, FIELD, 6.)], 1., &areas, &hidden, "test");
    ruler.tight.len()
}

#[test]
fn a_name_too_close_under_a_field_is_a_fault_unless_the_list_is_scrolled_there() {
    assert_eq!(names(74., None, false), 1, "2 px under the field");
    assert_eq!(names(80., None, false), 0, "8 px under it");
    assert_eq!(names(74., Some(30.), false), 1, "both in one scrolled list");
    assert_eq!(names(74., Some(72.), false), 0, "the field stands over the list, the name passes under it");
    assert_eq!(names(74., Some(30.), true), 0, "a name scrolled out of sight");
}

/// The texts and shapes too close to the card's side.
fn edges(items: Vec<PaintedItem>) -> usize {
    let mut ruler = ruler();
    ruler.measure_edges(&on_card(items), 1., &[], "test");
    ruler.edges.len()
}

#[test]
fn a_text_too_close_to_its_cards_side_is_a_fault_also_in_a_tab() {
    let tab = |left: f32| {
        let mut tab = shape(1, [left, 40., 76., 28.], 6.);
        tab.border_color = gpui::black();
        PaintedItem::Quad(tab)
    };
    // (Ten letters of a test's 7.2 px; the app's are about 6.)
    let name = |left: f32| text("Horizontal", [left, 46., 72., 16.]);
    let wide = |left: f32| text("Components", [left, 46., 72., 16.]);
    assert_eq!(edges(vec![tab(8.), name(10.)]), 0, "in the middle of its tab the real letters have room");
    assert_eq!(edges(vec![tab(4.), wide(6.)]), 1, "wide letters in a tab near the side");
    assert_eq!(edges(vec![tab(2.), name(4.)]), 1, "a tab too close to the side");
    assert_eq!(edges(vec![tab(8.), name(8.5)]), 1, "not in the middle of its tab");
    assert_eq!(edges(vec![name(10.)]), 1, "a bare text");
    assert_eq!(edges(vec![PaintedItem::Quad(shape(1, [2., 40., 296., 32.], 6.))]), 1, "a field");
    assert_eq!(edges(vec![PaintedItem::Quad(shape(1, FIELD, 6.))]), 0, "a field with its room");
}

fn ends(items: Vec<PaintedItem>) -> Ruler {
    let mut ruler = ruler();
    ruler.measure_ends(&on_card(items), 1., [900., 560.], &[], &[], "test");
    ruler
}

#[test]
fn a_line_too_close_to_a_field_is_a_fault_where_it_shows() {
    let field = || PaintedItem::Quad(shape(1, FIELD, 6.));
    let row = |place, seen| PaintedItem::Quad(lined(place, seen));
    assert_eq!(ends(vec![field(), row([8., 30., 284., 45.], 45.)]).tight.len(), 1, "2 px under the field");
    assert_eq!(ends(vec![field(), row([8., 30., 284., 52.], 52.)]).tight.len(), 0, "9 px under it");
    assert_eq!(ends(vec![field(), row([8., 30., 284., 70.], 45.)]).tight.len(), 0, "a piece of a row whose line is further down");
}

#[test]
fn what_runs_out_of_its_card_is_a_fault() {
    let long = PaintedItem::Quad(shape(1, [200., 40., 120., 32.], 6.));
    assert_eq!(ends(vec![long]).out.len(), 1);
    assert_eq!(ends(vec![PaintedItem::Quad(shape(1, FIELD, 6.))]).out.len(), 0);
}

#[test]
fn a_card_that_ends_under_the_tabs_is_a_fault_unless_it_is_a_menu_or_dims_the_window() {
    let ruler = ruler().over_tabs(px(40.));
    let under = |bottom: f32, behind: &[Quad], names: &[(String, Bounds<Pixels>)]| ruler.under_tabs([10., 60., 290., bottom], 5, behind, 1., names);
    let mut dimmed = shape(1, [0., 0., 900., 560.], 0.);
    dimmed.background = gpui::black().opacity(0.4).into();
    let view = shape(1, [0., 0., 900., 560.], 0.);
    let item = |name: &str| [(name.to_string(), at([14., 520., 272., 28.]))];
    assert!(under(548., &[view], &item("form-label-depth")));
    assert!(!under(520., &[view], &[]), "ends where the tabs begin");
    assert!(!under(548., &[dimmed], &[]), "a dialog over the whole window");
    assert!(!under(548., &[], &item("menu:Rename")), "a menu lies over the tabs");
    assert!(!self::ruler().under_tabs([10., 60., 290., 548.], 5, &[], 1., &[]), "a window without tabs");
}

#[test]
fn a_view_alone_gets_only_the_room_above_the_tabs() {
    let ruler = ruler().above_tabs(px(56.));
    assert_eq!(ruler.smallest, size(px(900.), px(504.)));
}

#[test]
fn a_list_with_less_than_two_rows_is_a_fault_unless_a_scrolled_box_cuts_it() {
    let low = |boxes: &[([f32; 4], f32)]| {
        let mut ruler = ruler();
        ruler.measure_low(&boxes.iter().map(|&(b, hidden)| (at(b), px(hidden))).collect::<Vec<_>>(), "test");
        ruler.low.len()
    };
    assert_eq!(low(&[([8., 100., 280., 0.], 90.)]), 1, "no room at all");
    assert_eq!(low(&[([8., 100., 280., 20.], 90.)]), 1, "half a row");
    assert_eq!(low(&[([8., 100., 280., 56.], 90.)]), 0, "two rows");
    assert_eq!(low(&[([8., 100., 280., 20.], 0.)]), 0, "nothing out of sight");
    assert_eq!(low(&[([8., 380., 280., 20.], 90.), ([0., 60., 300., 340.], 200.)]), 0, "cut by the box it scrolls in");
    let page = ([0., 60., 300., 400.], 900.);
    assert_eq!(low(&[([8., 3620., 280., 0.], 90.), page]), 0, "far down a page that scrolls");
    assert_eq!(low(&[([8., 3620., 280., 0.], 90.), (page.0, 0.)]), 1, "below the window with nothing to bring it up");
    assert_eq!(low(&[([8., 468., 280., 0.], 90.), page]), 1, "squeezed out under another list");
}

#[test]
fn a_box_around_a_button_from_side_to_side_has_its_corner_and_the_room() {
    let corners = |corner: f32, button: [f32; 4]| {
        let mut ruler = ruler();
        ruler.measure_corners(&[card(), shape(1, [16., 40., 268., 200.], corner), shape(2, button, 8.)], 1., &[], "test");
        ruler.corners.len()
    };
    let foot = [20., 204., 260., 32.];
    assert_eq!(corners(8., foot), 1, "as round as the button, 4 px from its foot");
    assert_eq!(corners(12., foot), 0, "the button's 8 and 4 px of room");
    assert_eq!(corners(8., [20., 44., 260., 32.]), 1, "a field at its top");
    assert_eq!(corners(8., [20., 120., 260., 32.]), 0, "far from its corners");
    assert_eq!(corners(8., [120., 204., 160., 32.]), 0, "at one corner only");
    assert_eq!(corners(8., [16., 208., 268., 32.]), 0, "a joined row without room");
}

#[test]
fn every_field_ends_where_a_switchs_row_does() {
    let switches = |fields: &[[f32; 4]]| {
        let mut quads = vec![card(), shape(1, [250., 14., 36., 20.], 10.)];
        quads.extend(fields.iter().map(|f| shape(1, *f, 8.)));
        let mut ruler = ruler();
        ruler.measure_switches(&quads, 1., &[], "test");
        ruler.switches.len()
    };
    let wide = [8., 40., 284., 32.];
    assert_eq!(switches(&[wide, [140., 80., 152., 32.]]), 0, "all at the row's end, 6 px outside the switch");
    assert_eq!(switches(&[wide, [140., 80., 146., 32.]]), 1, "a field beside its name that ends with the switch");
    assert_eq!(switches(&[wide, [140., 80., 130., 32.], [272., 80., 20., 32.]]), 0, "a button follows it");
}

#[test]
fn colours_one_step_apart_are_not_the_same() {
    let grey = |blue: u8| gpui::rgb(0x3b3b00 + u32::from(blue)).into();
    assert!(same_colour(grey(0x3f), grey(0x3f)));
    assert!(!same_colour(grey(0x3e), grey(0x3f)), "dark: a button under the pointer on a tint, and a main button that is off");
}

#[test]
fn a_main_button_in_what_scrolls_is_a_fault() {
    let ink = gpui::hsla(0., 0., 0.09, 1.);
    let list = at([0., 60., 300., 340.]);
    let on = |dialogs: &[Bounds<Pixels>], fill: Hsla, place: [f32; 4], seen: Bounds<Pixels>, names: &[(String, Bounds<Pixels>)], hidden: f32| {
        let mut ruler = ruler().main_buttons(vec![ink]);
        let mut button = shape(1, place, 6.);
        (button.background, button.content_mask.bounds) = (fill.into(), seen.map(|v| ScaledPixels(f32::from(v))));
        ruler.measure_main_buttons(&[card(), button], 1., names, &[(list, px(hidden))], dialogs, "test");
        ruler.away.len()
    };
    let (place, card) = ([100., 340., 90., 32.], at([0., 0., 300., 400.]));
    let away = |fill: Hsla, place: [f32; 4], seen: Bounds<Pixels>, names: &[(String, Bounds<Pixels>)], hidden: f32| on(&[card], fill, place, seen, names, hidden);
    assert_eq!(on(&[], ink, place, list, &[], 80.), 0, "a page's section");
    assert_eq!(on(&[at([20., 80., 200., 60.])], ink, place, list, &[], 80.), 0, "a page with a menu over it");
    assert_eq!(away(ink, place, list, &[], 80.), 1, "in the scrolled part");
    assert_eq!(away(ink, place, list, &[], 0.), 0, "nothing out of sight");
    assert_eq!(away(ink, place, card, &[], 80.), 0, "over the scrolled part, not in it");
    assert_eq!(away(ink, [100., 20., 90., 32.], card, &[], 80.), 0, "above it");
    assert_eq!(away(white(), place, list, &[], 80.), 0, "a field");
    assert_eq!(away(ink, [100., 340., 20., 20.], list, &[], 80.), 0, "a check mark");
    let named = |place| [("main-button Insert".to_string(), at(place))];
    assert_eq!(away(white(), place, list, &named([100., 340., 90., 32.]), 80.), 1, "a plain button by its name");
    assert_eq!(away(white(), place, list, &named([100., 410., 90., 32.]), 80.), 0, "a plain one under the list");
}

#[test]
fn a_pages_sheet_is_no_dialog_but_a_menu_over_it_is_a_card() {
    let (sheet, menu) = (at([0., 0., 1200., 800.]), at([300., 200., 180., 240.]));
    assert_eq!(over_the_sheet(vec![menu, sheet]), [menu]);
    assert!(over_the_sheet(vec![sheet]).is_empty());
    assert!(over_the_sheet(vec![]).is_empty());
}

#[test]
fn a_pages_sheet_is_no_dialog_however_many_layers_its_shadow_has() {
    let (sheet, dialog) = (at([200., 0., 900., 600.]), at([400., 0., 300., 600.]));
    assert_eq!(over_the_sheet(vec![sheet, sheet, dialog, dialog]), [dialog, dialog]);
}

/// The icon buttons `high` px high and `gap` px beside a field that aren't as high as it.
#[cfg(debug_assertions)]
fn beside_a_field(high: f32, gap: f32) -> usize {
    let mut ruler = ruler();
    let place = at([200. + gap, 56. - high / 2., high, high]);
    let button = gpui::PressedItem { drawn: place, inset: point(px(0.), px(0.)), clicks: true, id: None, made: None };
    ruler.measure_beside_fields(&[(button, place)], &[card(), shape(1, [8., 40., 192., 32.], 6.)], 1., "test");
    ruler.neighbours.len()
}

#[test]
#[cfg(debug_assertions)]
fn an_icon_button_not_as_high_as_the_field_beside_it_is_a_fault() {
    assert_eq!(beside_a_field(28., 8.), 1, "28 px beside 32");
    assert_eq!(beside_a_field(40., 8.), 1, "40 px beside 32");
    assert_eq!(beside_a_field(32., 8.), 0, "as high as the field");
    assert_eq!(beside_a_field(20., 8.), 0, "the smallest step");
    assert_eq!(beside_a_field(28., 40.), 0, "not beside it");
}

/// The rules of [`even`] that `items` on a card break; fields are the shapes of order 1.
fn uneven(items: Vec<PaintedItem>, pointer: &[[f32; 4]]) -> Vec<&'static str> {
    let field = shape(1, FIELD, 6.).background.as_solid();
    let mut ruler = ruler().fields(field.into_iter().collect());
    let pointer: Vec<_> = pointer.iter().map(|p| at(*p)).collect();
    ruler.measure_even(&on_card(items), 1., &[], &pointer, "test");
    ruler.uneven.into_keys().collect()
}

/// A title and two tabs as wide as each other, `top` px down, whose names are `wide` px.
fn tabs(top: f32, wide: [f32; 2]) -> Vec<&'static str> {
    let track = PaintedItem::Quad(shape(3, [20., top, 200., 32.], 8.));
    let shown = PaintedItem::Quad(shape(4, [22., top + 2., 97., 28.], 6.));
    let name = |middle: f32, w: f32| text("Depth", [middle - w / 2., top + 8., w, 16.]);
    let items = vec![text("Title", [24., 16., 60., 16.]), track, shown, name(70.5, wide[0]), name(169.5, wide[1])];
    uneven(items, &[[20., top, 100., 32.], [120., top, 100., 32.]])
}

#[test]
fn every_tab_has_the_same_room_beside_its_name_and_8_px_under_the_header() {
    assert!(tabs(56., [60., 60.]).is_empty());
    assert_eq!(tabs(56., [40., 70.]), ["tabs without the same room beside every name"]);
    assert_eq!(tabs(56., [160., 160.]), ["tabs that need a wider dialog for 8 px beside every name"]);
    assert_eq!(tabs(50., [60., 60.]), ["tabs that don't begin 8 px under their dialog's header"]);
}

#[test]
fn switch_rows_right_under_each_other_stand_34_px_apart() {
    let [w, h] = SWITCH;
    let row = |top: f32| [text("Caps", [20., top, 60., 16.]), PaintedItem::Quad(shape(2, [240., top + 8. - h / 2., w, h], h / 2.))];
    let rows = |apart: f32| uneven(row(80.).into_iter().chain(row(80. + apart)).collect(), &[]);
    assert!(rows(34.).is_empty());
    assert_eq!(rows(38.), ["switch rows not 34 px apart"]);
    assert_eq!(rows(42.), ["switch rows not 34 px apart"]);
    assert!(rows(90.).is_empty(), "two groups");
}

#[test]
fn a_fields_text_begins_where_a_dropdowns_does_or_after_a_sign() {
    let begins = |from: f32| uneven(vec![PaintedItem::Quad(shape(1, FIELD, 6.)), text("Millimeter", [FIELD[0] + from, FIELD[1] + 8., 60., 16.])], &[]);
    assert!(begins(12.).is_empty());
    assert!(begins(36.).is_empty(), "after a sign");
    assert_eq!(begins(17.).len(), 1);
    assert_eq!(begins(27.).len(), 1);
}

#[test]
fn a_typed_text_belongs_to_the_box_that_shows_there() {
    let text = ("typed-1".to_string(), at([36., 48., 60., 16.]));
    let around = shape(1, [8., 40., 284., 32.], 8.);
    // The field of a list above it, shown down to `seen` px.
    let behind = |seen: f32| {
        let mut field = shape(2, [28., 38., 264., 32.], 8.);
        field.content_mask.bounds = at([0., 0., 300., 38. + seen]).map(|v| ScaledPixels(f32::from(v)));
        field
    };
    let frame = |seen: f32| typed_fields(&[around, behind(seen)], 1., std::slice::from_ref(&text))[0].frame;
    assert_eq!(frame(32.), at([28., 38., 264., 32.]), "the field in plain sight");
    assert_eq!(frame(2.), at([8., 40., 284., 32.]), "scrolled out behind it");
}

#[test]
fn fields_beside_their_names_begin_on_one_line_8_px_after_the_longest() {
    let row = |top: f32, name: f32, from: f32| [text("Label", [20., top + 8., name, 16.]), PaintedItem::Quad(shape(1, [from, top, 280. - from, 32.], 6.))];
    let rows = |name: f32, from: f32| uneven(row(60., name, 120.).into_iter().chain(row(100., name, from)).collect(), &[]);
    assert!(rows(60., 120.).is_empty());
    assert_eq!(rows(60., 140.), ["fields of one section that begin on different lines"]);
    assert_eq!(rows(96., 120.), ["a name closer than 8 px to the field beside it"]);
}
