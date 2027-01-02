//! What the ruler leaves out, and that the same fault in plain sight is still a fault.

use super::*;
use gpui::{ContentMask, Edges, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, white};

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
    Ruler::of([(20., 4.), (28., 6.), (32., 6.), (40., 8.), (48., 8.)], 2., 4., [px(11.), px(7.)])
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
    let under = |bottom: f32, behind: &[Quad], names: &[(String, Bounds<Pixels>)]| ruler.under_tabs([10., 60., 290., bottom], 5, behind, 1., names, SMALLEST);
    let mut dimmed = shape(1, [0., 0., 900., 560.], 0.);
    dimmed.background = gpui::black().opacity(0.4).into();
    let view = shape(1, [0., 0., 900., 560.], 0.);
    let item = |name: &str| [(name.to_string(), at([14., 520., 272., 28.]))];
    assert!(under(548., &[view], &item("form-label-depth")));
    assert!(!under(520., &[view], &[]), "ends where the tabs begin");
    assert!(!under(548., &[dimmed], &[]), "a dialog over the whole window");
    assert!(!under(548., &[], &item("menu:Rename")), "a menu lies over the tabs");
    assert!(!self::ruler().under_tabs([10., 60., 290., 548.], 5, &[], 1., &[], SMALLEST), "a window without tabs");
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
fn a_list_open_over_a_field_is_not_a_box_around_it() {
    let corners = |outer: [f32; 4]| {
        let mut ruler = ruler();
        ruler.measure_corners(&[card(), shape(1, outer, 6.), shape(2, [20., 44., 276., 46.], 6.)], 1., &[], "test");
        ruler.corners.len()
    };
    assert_eq!(corners([16., 40., 284., 32.]), 0, "a row 46 high doesn't stand in a field 32 high");
    assert_eq!(corners([16., 40., 284., 100.]), 1, "the same row in a box that holds it");
}

#[test]
fn a_name_under_an_open_list_is_not_measured() {
    let place = at([12., 60., 60., 16.]);
    let name = || text("Depth", [12., 60., 60., 16.]);
    let list = |alpha: f32| {
        let mut list = shape(1, [8., 40., 284., 120.], 8.);
        list.background = white().opacity(alpha).into();
        PaintedItem::Quad(list)
    };
    assert!(lies_under(&on_card(vec![name(), list(1.)]), 1., place), "the list painted over it");
    assert!(lies_under(&on_card(vec![name(), list(1.), text("ISO 2768-m", [20., 54., 60., 16.])]), 1., place), "a row's text in its place");
    assert!(!lies_under(&on_card(vec![list(1.), name()]), 1., place), "a name in the list");
    assert!(!lies_under(&on_card(vec![name(), list(0.5)]), 1., place), "seen through what lies over it");
    assert!(!lies_under(&on_card(vec![name()]), 1., place), "nothing over it");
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

/// What the ruler says of a checkbox at 100..113 whose label's lines are 21 high and begin at `top`.
fn checks(top: f32) -> usize {
    let mut check = shape(1, [12., 100., 13., 13.], 4.);
    (check.border_color, check.border_widths) = (gpui::black(), Edges::all(ScaledPixels(1.)));
    let mut ruler = ruler();
    ruler.measure_checks(&on_card(vec![PaintedItem::Quad(check), text("Import appearances", [33., top, 120., 21.]), text("of every file", [33., top + 21., 90., 21.])]), 1., "test");
    ruler.checks.len()
}

#[test]
fn a_checkbox_stands_in_the_middle_of_its_labels_first_line() {
    assert_eq!(checks(96.), 0);
    assert_eq!(checks(108.), 1, "12 px over it, as in the Import dialog");
}

struct TwoRows;

impl gpui::Render for TwoRows {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        let row = |name: &'static str| div().id(name).debug_selector(move || name.into()).w(px(200.)).h(px(32.)).child(name);
        div()
            .child(row("lit").cursor_pointer().hover(|d| d.bg(gpui::black())))
            .child(row("dead").cursor_pointer())
            .child(div().id("line").debug_selector(|| "line".into()).w(px(200.)).h(px(32.)).cursor_pointer().hover(|d| d.underline()).child("line"))
            .child(row("outlined").cursor_pointer().bg(white()).border(px(1.)).border_color(gpui::red()).hover(|d| d.border_color(gpui::black())))
            .child(row("chosen").cursor_pointer().bg(gpui::blue()))
            .child(row("words"))
    }
}

#[gpui::test]
fn a_row_with_the_hand_that_stays_as_it_is_is_a_fault(cx: &mut TestAppContext) {
    let window = cx.add_window(|_, _| TwoRows).into();
    cx.run_until_parked();
    let mut ruler = ruler().standing(vec![gpui::blue()]);
    ruler.measure_under_pointer(cx, window, "test", None, redraw);
    assert_eq!(ruler.unlit.into_keys().collect::<Vec<_>>(), ["dead \"dead\", 200 × 32"]);
}

struct LongList;

impl gpui::Render for LongList {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        let row = |k: usize| div().id(k).flex_none().w(px(200.)).h(px(32.)).cursor_pointer().hover(|d| d.bg(gpui::black())).child("row");
        div().id("list").w(px(200.)).h(px(96.)).flex().flex_col().overflow_y_scroll().children((0..9).map(row))
    }
}

/// The wheel leaves the pointer in the middle of the list: the row there is no more at rest than any other.
#[gpui::test]
fn a_row_the_wheel_brings_under_the_pointer_lights_up(cx: &mut TestAppContext) {
    let window: AnyWindowHandle = cx.add_window(|_, _| LongList).into();
    cx.run_until_parked();
    redraw(cx, window);
    assert_eq!(scrolled(cx, window).len(), 1);
    let mut ruler = ruler();
    ruler.measure_hovered(cx, window, "test", redraw);
    assert!(ruler.unlit.is_empty(), "{:?}", ruler.unlit);
}

struct SmallTargets;

impl gpui::Render for SmallTargets {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        let target = |id: &'static str, wide: f32, high: f32| div().id(id).flex_none().w(px(wide)).h(px(high)).on_click(|_, _, _| {});
        let out_of_sight = div().w(px(100.)).h(px(20.)).flex().flex_col().overflow_hidden().child(target("whole", 100., 20.)).child(target("hidden", 10., 20.));
        div()
            .child(target("arrow", 12., 32.))
            .child(target("low", 200., 16.))
            .child(target("square", 20., 20.))
            .child(target("rel-split", 5., 200.))
            .child(div().id("mark").size(px(10.)))
            .child(out_of_sight)
    }
}

struct Fields {
    across: bool,
    shared: bool,
    line: bool,
}

impl gpui::Render for Fields {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        let (across, shared) = (self.across, self.shared);
        let field = |id: &'static str| div().id(id).flex_none().w(px(200.)).h(px(32.)).on_click(|_, _, _| {});
        let line = div().row_break().flex_none().map(|d| if across { d.w(px(1.)).h(px(32.)) } else { d.w(px(200.)).h(px(1.)) }).bg(gpui::black());
        let form = div().flex().gap(px(if self.line { 4. } else { 8. })).map(|d| if across { d } else { d.flex_col() });
        let form = form.child(field("first")).children(self.line.then_some(line)).child(field("second"));
        match (shared, across) {
            (true, true) => form.joined(),
            (true, false) => form.shares_rows(),
            _ => form,
        }
    }
}

/// A dialog that opens `top` px down and is 300 px high.
struct Opens {
    top: f32,
}

impl gpui::Render for Opens {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        let shadow = gpui::BoxShadow { color: gpui::black(), offset: point(px(0.), px(8.)), blur_radius: px(24.), spread_radius: px(0.), inset: false };
        div().size_full().child(div().absolute().left(px(300.)).top(px(self.top)).w(px(288.)).h(px(300.)).bg(white()).shadow(vec![shadow]))
    }
}

#[gpui::test]
fn a_dialog_a_laptops_window_cuts_off_is_a_fault_in_every_look(cx: &mut TestAppContext) {
    for (top, cut) in [(400., 0), (500., 1), (700., 2)] {
        let window = cx.add_window(|_, _| Opens { top }).into();
        cx.run_until_parked();
        let mut ruler = Ruler { only_gaps: true, ..ruler() };
        ruler.measure(cx, window, "test");
        assert_eq!(ruler.cut.len(), cut, "{top} px down: {:?}", ruler.cut);
    }
}

#[cfg(debug_assertions)]
#[gpui::test]
fn a_space_between_two_neighbours_that_neither_takes_is_a_fault(cx: &mut TestAppContext) {
    for (across, said) in [(false, "8 px between first"), (true, "8 px across between first")] {
        for (shared, line, faults) in [(false, false, 1), (true, false, 0), (false, true, 0)] {
            let window = cx.add_window(|_, _| Fields { across, shared, line }).into();
            cx.run_until_parked();
            let mut ruler = ruler();
            ruler.measure_dead(cx, window, "test");
            assert_eq!(ruler.dead.len(), faults, "across {across}, shared {shared}, line {line}: {:?}", ruler.dead);
            assert!(ruler.dead.keys().all(|at| at.starts_with(said)), "{:?}", ruler.dead);
        }
    }
}

#[cfg(debug_assertions)]
#[gpui::test]
fn what_takes_a_click_is_as_large_as_the_smallest_item(cx: &mut TestAppContext) {
    let window = cx.add_window(|_, _| SmallTargets).into();
    cx.run_until_parked();
    let mut ruler = ruler();
    ruler.measure_tiny(cx, window, "test");
    let said: Vec<_> = ruler.tiny.keys().filter_map(|at| at.rsplit_once(", ")).map(|(at, _)| at.to_string()).collect();
    assert_eq!(said, ["arrow, 12.0 × 32.0", "low, 200.0 × 16.0"]);
}

struct Covered;

impl gpui::Render for Covered {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        let row = |name: &'static str| div().id(name).w(px(200.)).h(px(32.)).cursor_pointer().on_click(|_, _, _| {}).child(name);
        let close = div().absolute().top_0().left_0().size(px(32.)).cursor_pointer().on_mouse_down(gpui::MouseButton::Left, |_, _, _| {});
        div().child(row("covered")).child(row("in sight")).child(close.occlude())
    }
}

/// What lies under a dialog isn't what the pointer is on there.
#[cfg(debug_assertions)]
#[gpui::test]
fn what_lies_under_something_else_takes_no_click(cx: &mut TestAppContext) {
    let window = cx.add_window(|_, _| Covered).into();
    cx.run_until_parked();
    let ruler = ruler();
    let square = |y: f32| at([8., y, 16., 16.]);
    assert_eq!(ruler.pressed_at(cx, window, square(8.).center()), "");
    assert_eq!(click_target(cx, window, square(8.)), square(8.));
    assert!(ruler.pressed_at(cx, window, square(40.).center()).starts_with(", in sight "));
    assert_eq!(click_target(cx, window, square(40.)), at([0., 32., 200., 32.]));
}

struct ChosenRows;

impl gpui::Render for ChosenRows {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        let row = |name: &'static str| div().id(name).debug_selector(move || name.into()).w(px(96.)).h(px(32.)).cursor_pointer().on_click(|_, _, _| {}).child(name);
        let tab = |name: &'static str| row(name).bg(gpui::blue());
        div()
            .child(div().flex().joined().gap(px(8.)).child(tab("first")).child(tab("second")).child(row("dead")))
            .child(row("in a card").bg(gpui::blue()).shape_inset(px(4.), px(1.)))
    }
}

#[cfg(debug_assertions)]
#[gpui::test]
fn a_chosen_tab_is_looked_for_where_it_is_drawn(cx: &mut TestAppContext) {
    let window = cx.add_window(|_, _| ChosenRows).into();
    cx.run_until_parked();
    let mut ruler = ruler().standing(vec![gpui::blue()]);
    ruler.measure_under_pointer(cx, window, "test", None, redraw);
    let said: Vec<_> = ruler.unlit.keys().filter_map(|at| at.rsplit_once(", ")).map(|(at, _)| at.to_string()).collect();
    assert_eq!(said, ["dead \"dead\", 96 × 32"]);
}

/// The icon buttons `high` px high and `gap` px beside a field that aren't as high as it.
#[cfg(debug_assertions)]
fn square_buttons(corner: f32, beside: Option<[f32; 4]>) -> usize {
    let mut ruler = ruler();
    let place = at([40., 40., 28., 28.]);
    let button = gpui::PressedItem { drawn: place, inset: Point::default(), clicks: true, id: None, made: None };
    let quads: Vec<_> = [card(), shape(1, [40., 40., 28., 28.], corner)].into_iter().chain(beside.map(|b| shape(1, b, 0.))).collect();
    ruler.measure_square(&[(button, place)], &quads, 1., "test");
    ruler.square.len()
}

#[test]
#[cfg(debug_assertions)]
fn an_icon_button_with_square_corners_is_a_fault_unless_it_stands_in_a_joined_row() {
    assert_eq!(square_buttons(0., None), 1);
    assert_eq!(square_buttons(0., Some([76., 40., 28., 28.])), 1, "one 8 px further on");
    assert_eq!(square_buttons(0., Some([68., 40., 28., 28.])), 0, "joined");
    assert_eq!(square_buttons(6., None), 0);
}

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

/// A label's grey in these tests.
fn grey() -> Hsla {
    gpui::hsla(0., 0., 0.4, 1.)
}

fn with_fields() -> Ruler {
    ruler().fields(shape(1, FIELD, 6.).background.as_solid().into_iter().collect(), grey())
}

#[test]
fn a_value_in_the_grey_of_a_label_is_a_fault() {
    let faults = |ink: Hsla| {
        let (mut ruler, place) = (with_fields(), [FIELD[0] + 12., FIELD[1] + 8., 60., 16.]);
        ruler.note_labels(vec![("30 mm".into(), at(place), ink)]);
        ruler.measure_even(&on_card(vec![PaintedItem::Quad(shape(1, FIELD, 6.)), text("30 mm", place)]), 1., &[], &[], "test");
        ruler.uneven.into_keys().collect::<Vec<_>>()
    };
    assert_eq!(faults(grey()), ["a value in its field in the grey of a label"]);
    assert!(faults(gpui::hsla(0., 0., 0.1, 1.)).is_empty(), "the text's own colour");
}

/// The rules of [`even`] that `items` on a card break; fields are the shapes of order 1.
fn uneven(items: Vec<PaintedItem>, pointer: &[[f32; 4]]) -> Vec<&'static str> {
    let mut ruler = with_fields();
    let pointer: Vec<_> = pointer.iter().map(|p| at(*p)).collect();
    ruler.measure_even(&on_card(items), 1., &[], &pointer, "test");
    ruler.uneven.into_keys().collect()
}

/// A title and two tabs as wide as each other, `top` px down, whose names are `wide` px.
fn tabs(top: f32, wide: [f32; 2]) -> Vec<&'static str> {
    named_tabs(top, ["Depth"; 2], wide)
}

fn named_tabs(top: f32, names: [&str; 2], wide: [f32; 2]) -> Vec<&'static str> {
    let track = PaintedItem::Quad(shape(3, [20., top, 200., 32.], 8.));
    let shown = PaintedItem::Quad(shape(4, [22., top + 2., 97., 28.], 6.));
    let name = |n: usize, middle: f32| text(names[n], [middle - wide[n] / 2., top + 8., wide[n], 16.]);
    let items = vec![text("Title", [24., 16., 60., 16.]), track, shown, name(0, 70.5), name(1, 169.5)];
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
fn a_tabs_cut_name_leaves_less_than_a_letter_at_each_side() {
    let cut = |w: f32| named_tabs(56., ["Every part", "Every part's material"], [80., w]);
    assert!(cut(72.).is_empty(), "\"Every par…\", 4 px more at each side");
    assert_eq!(cut(60.), ["tabs without the same room beside every name"], "two letters more had fitted");
    assert_eq!(named_tabs(56., ["Every part", "Material"], [80., 64.]), ["tabs without the same room beside every name"], "whole, not cut");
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
fn fields_beside_their_names_begin_on_one_line_12_px_after_the_longest() {
    let row = |top: f32, name: f32, from: f32| [text("Label", [20., top + 8., name, 16.]), PaintedItem::Quad(shape(1, [from, top, 280. - from, 32.], 6.))];
    let rows = |name: f32, from: f32| uneven(row(60., name, 120.).into_iter().chain(row(100., name, from)).collect(), &[]);
    assert!(rows(60., 120.).is_empty());
    assert_eq!(rows(60., 140.), ["fields of one section that begin on different lines"]);
    assert!(rows(88., 120.).is_empty());
    assert_eq!(rows(90., 120.), ["a name closer than 12 px to what stands beside it"]);
}

#[test]
fn a_name_keeps_12_px_to_a_switch_and_a_button_too() {
    let row = |name: f32, control: [f32; 4], corner: f32| uneven(vec![text("Label", [20., 68., name, 16.]), PaintedItem::Quad(shape(2, control, corner))], &[]);
    for (control, corner) in [([240., 66., 36., 20.], 10.), ([240., 60., 40., 32.], 6.)] {
        assert!(row(208., control, corner).is_empty());
        assert_eq!(row(215., control, corner), ["a name closer than 12 px to what stands beside it"]);
    }
}

#[test]
fn what_stands_under_a_dialogs_document_switch_keeps_8_px_from_it() {
    let faults = |room: f32| {
        let mut ruler = with_fields();
        ruler.measure_even(&on_card(vec![text("two-blocks", [24., 88. + room, 80., 16.])]), 1., &[("source-tabs".into(), at([20., 56., 200., 32.]))], &[], "test");
        ruler.uneven.into_keys().collect::<Vec<_>>()
    };
    assert_eq!(faults(4.), ["something closer than 8 px under a dialog's document switch"]);
    assert!(faults(8.).is_empty());
}

/// The boxes that end apart: a field at 8..292 on the card, and one 2 px further in, in a list's box with a line alone.
fn ends_apart(list_line: bool) -> usize {
    let mut frame = shape(1, [8., 80., 284., 200.], 8.);
    (frame.background, frame.border_color, frame.border_widths) = (gpui::transparent_black().into(), gpui::black(), Edges::all(ScaledPixels(1.)));
    let mut items = vec![PaintedItem::Quad(shape(1, FIELD, 6.)), PaintedItem::Quad(shape(1, [10., 84., 280., 32.], 6.))];
    if list_line {
        items.push(PaintedItem::Quad(frame));
    }
    let mut ruler = ruler();
    ruler.measure_ends(&on_card(items), 1., [300., 400.], &[], &[], "test");
    ruler.ends.len()
}

#[test]
fn a_row_in_a_box_drawn_after_it_stands_in_that_box() {
    assert_eq!(ends_apart(false), 1, "both on the card");
    assert_eq!(ends_apart(true), 0, "one in a list's box");
}

/// The faults of a name that ends 1 px before its field behind a dialog, whose line alone is drawn last; `filled` draws the
/// dialog's own card between.
fn behind_a_dialog(filled: bool) -> usize {
    const DIALOG: [f32; 4] = [4., 20., 292., 300.];
    let mut line = shape(3, DIALOG, 12.);
    (line.background, line.border_color, line.border_widths) = (gpui::transparent_black().into(), gpui::black(), Edges::all(ScaledPixels(1.)));
    let mut items = vec![PaintedItem::Quad(shape(1, [100., 40., 180., 32.], 6.)), text("mmmm", [20., 48., 53.2, 16.])];
    if filled {
        items.push(PaintedItem::Quad(shape(2, DIALOG, 12.)));
    }
    items.push(PaintedItem::Quad(line));
    let mut ruler = ruler();
    ruler.measure_ends(&on_card(items), 1., [300., 400.], &[], &[], "test");
    ruler.tight.len()
}

#[test]
fn what_a_dialog_lies_over_is_not_measured_as_in_it() {
    assert_eq!(behind_a_dialog(false), 1, "in plain sight");
    assert_eq!(behind_a_dialog(true), 0, "under the dialog's card");
}

#[test]
#[should_panic(expected = "a look it asked for")]
fn a_test_that_asked_for_no_look_cant_measure() {
    Ruler::new([(20., 4.); 5], 2., 4., [px(11.), px(7.)]);
}
