//! Classic draws what v0.4.111 drew. `noshape-theme`'s table of colours holds the roles; these are the places where a
//! component takes one of two roles, or stands a pixel higher.

use crate::*;
use gpui::TestAppContext;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Background, Bounds, BoxShadow, Context, CursorStyle, Modifiers, Pixels, Render, VisualTestContext, Window, WindowBounds, WindowOptions, div, hsla, point, px, size};

struct Stage(fn() -> AnyElement);

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().flex_col().items_start().p(px(20.)).child(div().debug_selector(|| "it".into()).child((self.0)()))
    }
}

/// Draws an element near the window's corner in Classic light and dark, and calls `check` with the window and whether it is dark.
fn in_classic(cx: &mut TestAppContext, element: fn() -> AnyElement, check: impl Fn(&mut VisualTestContext, bool)) {
    in_themes(cx, [("classic-light", false), ("classic-dark", true)], element, check);
}

/// The same in the new look.
fn in_new(cx: &mut TestAppContext, element: fn() -> AnyElement, check: impl Fn(&mut VisualTestContext, bool)) {
    in_themes(cx, [("light", false), ("dark", true)], element, check);
}

fn in_themes(cx: &mut TestAppContext, themes: [(&str, bool); 2], element: fn() -> AnyElement, check: impl Fn(&mut VisualTestContext, bool)) {
    cx.update(gpui_kit::init);
    for (theme, dark) in themes {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(400.), px(200.)) };
            let window = cx.update(|cx| cx.open_window(WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() }, |_, cx| cx.new(|_| Stage(element))).unwrap());
            let mut cx = VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            check(&mut cx, dark);
        });
    }
}

fn hex(colour: u32) -> Background {
    paint(Color::rgb(colour)).into()
}

/// The fills drawn at rest, or with the pointer on the middle of the element.
fn fills(cx: &mut VisualTestContext, hovered: bool) -> Vec<Background> {
    let middle = cx.debug_bounds("it").unwrap().center();
    cx.simulate_mouse_move(if hovered { middle } else { point(px(390.), px(190.)) }, None, Modifiers::default());
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    cx.filled_shapes().into_iter().map(|(_, fill)| fill).collect()
}

fn outline(of: &mut impl Styled) -> Option<Hsla> {
    of.style().border_color
}

fn themes(check: impl Fn(bool)) {
    for (theme, dark) in [("classic-light", false), ("classic-dark", true)] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || check(dark));
    }
}

#[gpui::test]
fn a_dialogs_main_button_is_the_same_blue_in_dark(cx: &mut TestAppContext) {
    in_classic(cx, || button("ok", "OK", Kind::Primary, State::Idle).into_any_element(), |cx, dark| {
        assert_eq!(fills(cx, false), [hex(0x1651b0)], "dark: {dark}");
        assert_eq!(fills(cx, true), [hex(0x769fcc)], "hovered, dark: {dark}");
    });
}

/// 15 % of the blue over whatever is behind it: a dialog may stay light in dark.
#[gpui::test]
fn a_disabled_main_button_lets_the_dialog_through(cx: &mut TestAppContext) {
    in_classic(cx, || button("ok", "OK", Kind::Primary, State::Disabled).into_any_element(), |cx, dark| {
        assert_eq!(fills(cx, false), [Background::from(paint(Color::rgb(0x1651b0).with_alpha(0.15)))], "dark: {dark}");
    });
}

#[gpui::test]
fn an_icon_button_that_is_on_keeps_the_hover_of_the_others(cx: &mut TestAppContext) {
    in_classic(cx, || icon_button("filter", div(), Kind::Ghost, State::On).into_any_element(), |cx, dark| {
        assert_eq!(fills(cx, false), [hex(if dark { 0x555555 } else { 0xeaeaea })], "dark: {dark}");
        assert_eq!(fills(cx, true), [hex(if dark { 0x666666 } else { 0xeaeaea })], "hovered, dark: {dark}");
    });
    in_classic(cx, || tool_button("tool", div(), None, State::On).into_any_element(), |cx, dark| {
        assert_eq!(fills(cx, true), [hex(0xdfdfdf)], "a running tool hovered, dark: {dark}");
    });
}

/// The fill seen `x` px from the element's left, with the pointer there and the button up or down.
fn seen(cx: &mut VisualTestContext, x: f32, held: bool) -> Option<Background> {
    let bounds = cx.debug_bounds("it").unwrap();
    let at = point(bounds.left() + px(x), bounds.center().y);
    cx.simulate_mouse_move(at, None, Modifiers::default());
    if held {
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, Modifiers::default());
    }
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let fill = cx.filled_shapes().into_iter().filter(|(shape, _)| shape.contains(&at)).map(|(_, fill)| fill).next_back();
    if held {
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, Modifiers::default());
    }
    fill
}

fn undo() -> Button {
    tool_button("undo", div(), None, State::Idle)
}

fn halves(off: [bool; 2]) -> AnyElement {
    still_group("undo-group", split_tool_button("undo", div(), State::Idle), tool_caret("undo-caret", div(), State::Idle), off).into_any_element()
}

/// In the new look a tool with nothing to do stays dark under the pointer, which shows no hand; in Classic it lights up,
/// as it always has.
#[gpui::test]
fn a_tool_with_nothing_to_do_stays_dark(cx: &mut TestAppContext) {
    let lights = |cx: &mut VisualTestContext| fills(cx, false) != fills(cx, true);
    in_new(cx, || still_button(undo(), true).into_any_element(), |cx, dark| assert!(!lights(cx), "dark: {dark}"));
    in_new(cx, || still_button(undo(), false).into_any_element(), |cx, dark| assert!(lights(cx), "dark: {dark}"));
    in_classic(cx, || still_button(undo(), true).into_any_element(), |cx, dark| assert!(lights(cx), "dark: {dark}"));
    let hand = |cx: &mut VisualTestContext| {
        fills(cx, true);
        cx.update(|window, _| window.hovered_cursor_style()) == Some(CursorStyle::PointingHand)
    };
    in_new(cx, || still_button(undo(), true).into_any_element(), |cx, dark| assert!(!hand(cx), "dark: {dark}"));
    in_new(cx, || still_button(undo(), false).into_any_element(), |cx, dark| assert!(hand(cx), "dark: {dark}"));
}

/// A kit button with a fill of its own shows the pointer: a value's, an outlined one, a drawing dialog's tool. Classic's keep
/// the kit's fills.
#[gpui::test]
fn a_button_with_a_fill_of_its_own_answers_the_pointer(cx: &mut TestAppContext) {
    use gpui_kit::component::button::ButtonVariants as _;
    fn own() -> Button {
        Button::new("own-fill").w(px(80.)).h(px(28.)).child("1")
    }
    for element in [
        (|| input_box(choice_value(own().ghost())).into_any_element()) as fn() -> AnyElement,
        || outlined(own()).into_any_element(),
        || pane_press(own().ghost()).into_any_element(),
    ] {
        in_new(cx, element, |cx, dark| assert_ne!(fills(cx, false), fills(cx, true), "dark: {dark}"));
    }
    let mut classic = |element: fn() -> AnyElement| {
        let seen = std::cell::RefCell::new(Vec::new());
        in_classic(cx, element, |cx, _| seen.borrow_mut().push([fills(cx, false), fills(cx, true)]));
        seen.into_inner()
    };
    assert_eq!(classic(|| pane_press(own().ghost()).into_any_element()), classic(|| pane_button(own().ghost()).into_any_element()));
    assert_eq!(classic(|| outlined(own()).into_any_element()), classic(|| own().outline().into_any_element()));
}

/// The view and its tools don't show through Measure, in any theme.
#[gpui::test]
fn nothing_shows_through_measure(cx: &mut TestAppContext) {
    fn panel() -> AnyElement {
        div().relative().w(px(360.)).h(px(150.)).child(measure_low(div().id("panel").h(px(100.)), Default::default(), Default::default())).into_any_element()
    }
    let solid = |cx: &mut VisualTestContext, dark| {
        let ground = role::surface_panel();
        assert_eq!(ground.a, 1., "dark: {dark}");
        assert!(fills(cx, false).contains(&ground.into()), "dark: {dark}");
    };
    in_new(cx, panel, solid);
    in_classic(cx, panel, solid);
}

/// Of a split tool only the half that can be used lights up; with both off nothing does. In Classic all of them light up.
#[gpui::test]
fn only_the_half_that_can_be_used_lights_up(cx: &mut TestAppContext) {
    /// Which halves are lit with the pointer on the tool, then on its arrow.
    fn lit(cx: &mut VisualTestContext) -> [[bool; 2]; 2] {
        let it = cx.debug_bounds("it").unwrap();
        let at = [it.left() + px(8.), it.right() - px(6.)].map(|x| point(x, it.center().y));
        let shown = |cx: &mut VisualTestContext, pointer| {
            cx.simulate_mouse_move(pointer, None, Modifiers::default());
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
            let shapes = cx.filled_shapes();
            at.map(|at| shapes.iter().filter(|(shape, _)| shape.contains(&at)).map(|(_, fill)| *fill).collect::<Vec<_>>())
        };
        let rest = shown(cx, point(px(390.), px(190.)));
        at.map(|pointer| {
            let now = shown(cx, pointer);
            [now[0] != rest[0], now[1] != rest[1]]
        })
    }
    in_new(cx, || halves([true, true]), |cx, dark| assert_eq!(lit(cx), [[false; 2]; 2], "dark: {dark}"));
    in_new(cx, || halves([true, false]), |cx, dark| assert_eq!(lit(cx), [[false; 2], [false, true]], "dark: {dark}"));
    in_new(cx, || halves([false, true]), |cx, dark| assert_eq!(lit(cx), [[true, false], [false; 2]], "dark: {dark}"));
    in_new(cx, || halves([false, false]), |cx, dark| assert!(lit(cx).iter().enumerate().all(|(i, lit)| lit[i]), "dark: {dark}"));
    in_classic(cx, || halves([true, true]), |cx, dark| assert!(lit(cx).iter().enumerate().all(|(i, lit)| lit[i]), "dark: {dark}"));
}

/// The arrow of a split tool is a step darker than its tool in light, the same in dark, whichever half is pointed at.
#[gpui::test]
fn a_split_tools_halves_keep_their_fills(cx: &mut TestAppContext) {
    let split = || tool_group("fillet", split_tool_button("tool", div(), State::Idle), tool_caret("arrow", div(), State::Idle)).into_any_element();
    in_classic(cx, split, |cx, dark| {
        let (tool, arrow) = if dark { (0x666666, 0x666666) } else { (0xeaeaea, 0xd7d7d7) };
        let wide = f32::from(cx.debug_bounds("it").unwrap().size.width);
        let side = t().size.control + t().size.icon / 2.;
        assert!(side < wide, "the arrow stands beside its tool");
        assert_eq!(seen(cx, 5., false), Some(hex(tool)), "the tool pointed at, dark: {dark}");
        let halves = |cx: &mut VisualTestContext| cx.filled_shapes().into_iter().map(|(_, fill)| fill).collect::<Vec<_>>();
        assert!(halves(cx).contains(&hex(arrow)), "its arrow then, dark: {dark}");
        assert!(!halves(cx).contains(&hex(0x555555)), "dark: {dark}");
        assert_eq!(seen(cx, side, false), Some(hex(arrow)), "the arrow pointed at, dark: {dark}");
        assert_eq!(seen(cx, side, true), Some(hex(arrow)), "the arrow held, dark: {dark}");
    });
}

/// A button held down is no darker than one pointed at in light.
#[gpui::test]
fn a_held_button_keeps_its_fill(cx: &mut TestAppContext) {
    let held = |cx: &mut VisualTestContext, dark: bool| assert_eq!(seen(cx, 8., true), Some(hex(if dark { 0x555555 } else { 0xeaeaea })), "dark: {dark}");
    in_classic(cx, || tool_button("tool", div(), None, State::Idle).into_any_element(), held);
    in_classic(cx, || button("second", "Update", Kind::Secondary, State::Idle).into_any_element(), held);
}

#[test]
fn outlines_that_differ_from_their_neighbours() {
    themes(|dark| {
        let pick = |light: u32, in_dark: u32| Some(paint(Color::rgb(if dark { in_dark } else { light })));
        assert_eq!(outline(&mut group_box(div(), false, false, true)), pick(0xbd3039, 0xbd3039), "a group in error, dark: {dark}");
        assert_eq!(outline(&mut value_box(div().id("value"), false, true)), pick(0xbd3039, 0xbd3039), "a value in error, dark: {dark}");
        assert_eq!(outline(&mut modal(div())), pick(0xdee2e6, 0x3c3c3c), "a dialog, dark: {dark}");
        assert_eq!(outline(&mut modal_form(div())), pick(0xdee2e6, 0x495057), "a release candidate, dark: {dark}");
        assert_eq!(outline(&mut strip_cell(div().id("table"), true, true)), pick(0xaaaaaa, 0xaaaaaa), "a table's button, dark: {dark}");
        assert_eq!(outline(&mut strip_close(div().id("repair"))), pick(0xaaaaaa, 0x888888), "Repair's button, dark: {dark}");
    });
}

/// Its chip stays cream in dark, so its name stays dark (live dark/dk-9a0).
#[test]
fn a_branchs_name_is_dark_on_its_light_chip() {
    themes(|dark| {
        assert_eq!(t().modal.branch, Color::rgb(0xfff4d6), "dark: {dark}");
        assert_eq!(t().modal.branch_text, Color::rgb(0x333333), "dark: {dark}");
    });
}

#[gpui::test]
fn a_colour_to_choose_is_the_one_you_get_in_dark_too(cx: &mut TestAppContext) {
    const YELLOW: u32 = 0xfab601;
    let darker = || paint(Color::rgb(0xdba517));
    assert_eq!(noshape_theme::shipped("classic-dark").unwrap().bridge_hex.0.iter().find(|m| m.0 == YELLOW).map(|m| m.1), Some(0xdba517), "the interface's own yellow is another one in dark");
    in_classic(cx, || appearance_swatch(div().id("it"), YELLOW, None::<gpui_kit::Div>).into_any_element(), |cx, dark| {
        assert!(fills(cx, false).contains(&hex(YELLOW)), "dark: {dark}: {:?}", fills(cx, false));
    });
    themes(|dark| {
        let shown = |mut cell: gpui_kit::Div| cell.style().background.clone();
        assert!(shown(page_swatch(div().bg(darker()), YELLOW)) == shown(div().bg(paint(Color::rgb(YELLOW)))), "dark: {dark}");
    });
}

/// A colour like the dialog's own ground would vanish without it.
#[test]
fn the_chosen_colour_has_an_outline_in_the_new_look() {
    let chosen = || outline(&mut appearance_chosen(px(66.), px(22.)));
    themes(|dark| assert_eq!(chosen(), None, "Classic, dark: {dark}"));
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            assert_eq!(chosen(), Some(paint(t().border.control)), "{theme}");
            assert_eq!(appearance_chosen_corner(), px(t().size.md.radius - t().size.border), "{theme}");
        });
    }
}

fn top(cx: &mut VisualTestContext, side: f32) -> Pixels {
    let row = cx.debug_bounds("it").unwrap().top();
    cx.filled_shapes().iter().find(|(b, _)| b.size == size(px(side), px(side))).expect("the box is drawn").0.top() - row
}

/// 27 px rows: a dialog's box in the middle, drawn at 7; a feature dialog's at 8.
#[gpui::test]
fn a_dialogs_checkbox_stands_a_pixel_higher(cx: &mut TestAppContext) {
    in_classic(cx, || modal_toggle("realign", "Realign", false).min_h(px(27.)).into_any_element(), |cx, dark| assert!(top(cx, 12.) < px(8.), "{} dark: {dark}", top(cx, 12.)));
    in_classic(cx, || toggle("merge", "Merge", false, false, State::Idle).min_h(px(27.)).into_any_element(), |cx, dark| assert_eq!(top(cx, 12.), px(8.), "dark: {dark}"));
}

/// A dialog's checkbox has room on its left only, and its label darkens under the pointer.
#[gpui::test]
fn a_dialogs_checkbox_ends_with_its_label(cx: &mut TestAppContext) {
    let boxed = || div().flex().child(modal_toggle("case", "Match case", false).child(div().debug_selector(|| "end".into()))).into_any_element();
    in_classic(cx, boxed, |cx, dark| assert_eq!(cx.debug_bounds("it").unwrap().right() - cx.debug_bounds("end").unwrap().right(), px(0.), "dark: {dark}"));
    themes(|dark| {
        assert_eq!(toggle::hover_ink(true), Color::rgb(if dark { 0xffffff } else { 0x333333 }));
        assert_eq!(toggle::hover_ink(false), t().boolean.ink_hover, "dark: {dark}");
    });
}

/// The one line of a title that opens: 12 px text on the usual line, in the middle of 26 px.
#[gpui::test]
fn an_opening_tooltips_title_stands_in_the_middle_of_its_band(cx: &mut TestAppContext) {
    in_classic(cx, || tip().child(tip_title(false).child(div().debug_selector(|| "title".into()).child("Filter inputs"))).into_any_element(), |cx, dark| {
        let (band, title) = (cx.debug_bounds("it").unwrap(), cx.debug_bounds("title").unwrap());
        assert_eq!(band.size.height, px(26.), "dark: {dark}");
        assert!((title.size.height - px(12. * 1.618)).abs() < px(0.6) && (title.top() - band.top() - px(3.3)).abs() < px(0.5), "{title:?} dark: {dark}");
    });
}

/// The history's, tab manager's and documents page's icon buttons: rounder than a toolbar's, filled alike on and pressed.
#[gpui::test]
fn a_pages_icon_button_keeps_its_corners_and_fills(cx: &mut TestAppContext) {
    themes(|dark| assert_eq!(t().tool.page_radius, 5., "dark: {dark}"));
    in_classic(cx, || page_icon_button("kind", div(), true, 30.).into_any_element(), |cx, dark| {
        assert_eq!(fills(cx, false), [hex(if dark { 0x555555 } else { 0xeaeaea })], "dark: {dark}");
        assert_eq!(fills(cx, true), [hex(if dark { 0x666666 } else { 0xeaeaea })], "dark: {dark}");
    });
}

/// Two greens, a step apart, as the drawings' dialogs had them.
#[gpui::test]
fn a_drawing_dialogs_tick_box_keeps_its_green(cx: &mut TestAppContext) {
    in_classic(cx, || drawing_accept(div().id("ok"), false).into_any_element(), |cx, dark| assert_eq!(fills(cx, false), [hex(0x009500)], "dark: {dark}"));
    in_classic(cx, || drawing_apply(div().id("ok"), false).into_any_element(), |cx, dark| assert_eq!(fills(cx, false), [hex(0x009400)], "dark: {dark}"));
    in_classic(cx, || drawing_apply(div().id("ok"), true).into_any_element(), |cx, dark| assert_eq!(fills(cx, false), [hex(0xcae8ca)], "dark: {dark}"));
}

fn fill(of: &mut impl Styled) -> Option<Background> {
    of.style().background.as_ref().and_then(|fill| fill.color())
}

/// A screen's own buttons stay blue, green and red in Classic, and are the look's own buttons in the others.
#[test]
fn a_screens_own_buttons_take_the_look() {
    let drawn = || div().id("own").bg(gpui_kit::rgb_static(0x1651b0));
    themes(|_| {
        for mut button in [page_primary(drawn(), true, None), page_primary(drawn(), false, None), page_danger(drawn(), true), page_second(drawn())] {
            assert_eq!(fill(&mut button), Some(hex(0x1651b0)));
        }
    });
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            assert_eq!(fill(&mut page_primary(drawn(), true, None)), Some(paint(t().action.fill).into()));
            assert_eq!(fill(&mut page_primary(drawn(), false, None)), Some(paint(t().button.off).into()));
            assert_eq!(fill(&mut page_danger(drawn(), true)), Some(paint(t().danger.fill).into()));
            assert_eq!(fill(&mut page_second(drawn())), Some(paint(t().button.secondary).into()));
        });
    }
}

/// What follows the pointer keeps the screen's own colour in Classic, and is filled and shaped as the look's own in the others.
/// What fades keeps its own strength in Classic; the new look has one for what can't be used and one for what stands back.
#[test]
fn one_strength_for_what_fades() {
    themes(|_| assert_eq!([faded(0.25), greyed(0.4), muted(0.5), whole(0.86)], [0.25, 0.4, 0.5, 0.86]));
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            assert_eq!([faded(0.25), greyed(0.25), whole(0.86)], [faded(0.5), greyed(0.5), 1.]);
            assert!(faded(0.25) < greyed(0.25));
            assert!(faded(0.25) < muted(0.5) && muted(0.5) < whole(0.86));
        });
    }
}

/// Picks and side panels: untouched in Classic.
#[test]
fn picks_and_side_panels_keep_classics_look() {
    themes(|_| {
        assert!(pane_pick(div()).style().background.is_none() && pane_pick(div()).style().corner_radii.top_left.is_none());
        assert!(pane_side(div()).style().background.is_none());
        assert!(side_header(div()).style().border_widths.top.is_none() && side_footer(div()).style().background.is_none());
    });
    noshape_theme::scoped(noshape_theme::shipped("light").unwrap(), || assert!(pane_pick(div()).style().background.is_some()));
}

/// A split button's halves: untouched in Classic, their outer ends round in the new look, the ends that meet square.
#[test]
fn split_buttons_end_round() {
    let half = |first| pane_half(div().id("half"), first, gpui_kit::rgb(0xeaeaea));
    themes(|_| {
        let corners = |first| half(first).style().corner_radii.clone();
        assert!([true, false].iter().all(|&first| corners(first).top_left.is_none() && corners(first).top_right.is_none()));
    });
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let (mut name, mut arrow) = (half(true), half(false));
            let (name, arrow) = (&name.style().corner_radii, &arrow.style().corner_radii);
            assert!(name.top_left.is_some() && name.bottom_left.is_some() && name.top_right.is_none());
            assert!(arrow.top_right.is_some() && arrow.bottom_right.is_some() && arrow.top_left.is_none());
        });
    }
}

#[test]
fn what_is_dragged_takes_the_look() {
    let drawn = || div().bg(gpui_kit::rgb_static(0x1651b0));
    themes(|_| {
        for mut ghost in [drag_pill(drawn(), false), tab_ghost(drawn())] {
            assert_eq!(fill(&mut ghost), Some(hex(0x1651b0)));
            assert!(ghost.style().corner_radii.top_left.is_none());
        }
    });
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            assert_eq!(fill(&mut drag_pill(drawn(), false)), Some(paint(t().accent.fill).into()));
            assert_eq!(fill(&mut tab_ghost(drawn())), Some(paint(t().shell.tab.on).into()));
        });
    }
}

/// A table's rows: striped in Classic, else a line above each but the first; its head has a line below only in Classic.
#[test]
fn a_tables_rows_keep_their_stripes_in_classic() {
    let stripe = gpui_kit::rgb(0xfafafa);
    let row = |first: bool| table_row(div().bg(stripe), first);
    let top = |first: bool| row(first).style().border_widths.top;
    themes(|_| {
        assert_eq!(fill(&mut row(false)), Some(stripe.into()));
        assert!(top(false).is_none() && page_head(div().h(px(44.))).style().size.height == div().h(px(44.)).style().size.height);
    });
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            assert_ne!(fill(&mut row(false)), Some(stripe.into()));
            assert!(top(true).is_none() && top(false).is_some() && page_head(div()).style().border_widths.bottom.is_some());
        });
    }
}

/// Text that stands low, on an underline, moves to the middle where the underline becomes a box.
#[test]
fn a_box_has_its_text_in_the_middle() {
    use gpui_kit::AlignItems;
    for (theme, middle) in [("light", AlignItems::Center), ("dark", AlignItems::Center), ("classic-light", AlignItems::FlexEnd)] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            assert_eq!(input_box(div().flex().items_end()).style().align_items, Some(middle), "{theme}");
        });
    }
}

/// The fill of an icon that is a switch is a square, 2 px from the next one's.
#[test]
fn an_icon_that_is_a_switch_stands_on_a_square() {
    let tool = || pane_tool(div().id("tool").size(md(30.)), true, gpui_kit::transparent_black());
    let size = |style: &gpui_kit::StyleRefinement| (style.size.width, style.size.height);
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let (side, gap) = (t().size.control, t().size.item_gap);
            assert_eq!(size(tool().style()), (Some(px(side + gap).into()), Some(px(side).into())));
            assert_eq!(tools_side(px(12.)), px(12. - gap / 2.));
        });
    }
    noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || {
        assert_eq!(size(tool().style()), (Some(px(30.).into()), Some(px(30.).into())));
        assert_eq!(tools_side(px(7.)), px(7.));
    });
}

/// A box around a field that draws its own text: 1 px beside it in Classic is no room of its own, 0 and 6 px are.
#[test]
fn what_is_typed_starts_where_a_dropdowns_value_does() {
    let sides = |mut field: gpui_kit::Div| (field.style().padding.left, field.style().padding.right);
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let beside: Option<gpui_kit::DefiniteLength> = Some(px(t().space.xs).into());
            assert_eq!(sides(input_box(div())), (beside, beside));
            assert_eq!(sides(input_box(div().px(px(1.)))), (beside, beside));
            assert_eq!(sides(input_box(div().px(px(0.)))), (Some(px(0.).into()), Some(px(0.).into())));
            assert_eq!(sides(input_box(div().pl(px(1.)).pr(px(6.)))), (beside, Some(px(6.).into())));
            assert_eq!(t().space.xs + f32::from(typed_side(0.)), t().select.left);
        });
    }
    noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || {
        assert_eq!(sides(input_box(div().px(px(1.)))), (Some(px(1.).into()), Some(px(1.).into())));
    });
}

/// A field that is typed in has a coloured line: its fill stays where its box was white, a tint of its own stays too.
#[test]
fn a_field_typed_in_keeps_its_fill() {
    let blue = gpui_kit::rgb(0x1651b0);
    let field = |own: u32| input_box(div().border_color(blue).bg(gpui_kit::rgb(own)));
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            assert_eq!(fill(&mut field(0xffffff)), Some(paint(t().surface.control).into()));
            assert_eq!(fill(&mut field(0xf9ebec)), Some(gpui_kit::rgb(0xf9ebec).into()));
        });
    }
}

/// A value looks like text, never like a placeholder; a colour of its own (a fault's red) stays.
#[test]
fn a_fields_value_has_the_colour_of_text() {
    let red = gpui_kit::rgb(0xd20000);
    let ink = |own: gpui_kit::Rgba| input_box(div().text_color(own)).style().text.color;
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            let text = Some(paint(t().text.primary));
            assert_eq!((ink(role::text_label()), ink(role::text_secondary())), (text, text), "{theme}");
            assert_eq!(ink(red), Some(red.into()), "{theme}");
        });
    }
    noshape_theme::scoped(noshape_theme::shipped("classic-light").unwrap(), || assert_eq!(ink(role::text_label()), Some(role::text_label().into())));
}

/// What only stands around or beside a card: nothing in Classic, whose lists keep their 5 px at a row's end.
#[test]
fn what_makes_room_for_cards_does_nothing_in_classic() {
    let round = || pane_round(div()).style().corner_radii.top_left.is_some();
    let room = || tree_fold(tree_sign(div())).style().margin.right.is_some() || list_guide(div()).style().visibility.is_some() || [tree_side(23., 1), tree_gap(3.), tree_title(4.), px(tree_level(19., 1))] != [23., 3., 4., 19.].map(px);
    let field = || line_field(div().h(px(26.)).text_size(px(12.)));
    themes(|_| {
        assert_eq!(appearance_tall(div(), 371.).style().size.height, Some(form_height(371.).into()));
        assert!(toolbar_middle(div()).style().inset.bottom.is_none() && toolbar_banner(div()).style().background.is_none());
        assert!(!round() && !room() && corner_shade().is_none() && field_frame().is_none());
        assert_eq!((list_end(), pane_margin()), (5., 0.));
        assert_eq!((list_room(10.), t().shell.list_side), (px(10.), 0.));
        assert!(pane_list(div()).style().padding.left.is_none() && side_line(div()).style().shape_inset.width.is_none());
        assert_eq!(side_text(6.), px(6.));
        assert_eq!((card_side_room(10.), bar_text_room(5.)), (px(10.), px(5.)));
        assert!(list_group(div()).style().margin.bottom.is_none() && list_group(div()).style().gap.height.is_none());
        assert_eq!(pane_top(div(), 30.).style().size.height, Some(px(30.).into()));
        assert_eq!(table_head(gpui_kit::rgb(0xeaeaea)), gpui_kit::rgb(0xeaeaea).into());
        assert_eq!(field().style().size.height, Some(px(26.).into()));
        assert_eq!(line_box(div()).style().size.height, None);
    });
    for theme in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || {
            assert!(round() && room() && corner_shade().is_some());
            assert_eq!((list_end(), pane_margin()), (0., t().shell.side));
            assert_eq!((list_room(10.), t().shell.list_side), (px(0.), t().space.sm));
            assert_eq!(pane_list(div()).style().padding.left, Some(px(t().shell.list_side).into()));
            assert_eq!(side_line(div()).style().shape_inset.width, Some(px(t().shell.list_side)));
            assert_eq!(side_text(6.), px(t().shell.list_side + t().space.sm), "as far inside the fill as in the other lists");
            assert_eq!((card_side_room(10.), bar_text_room(5.)), (px(12.), px(12. - t().form.pad)));
            assert_eq!(field().style().size.height, Some(px(t().size.control).into()));
        });
    }
}

/// A colour typed into a screen stays that colour in Classic, and is the theme's in light and dark.
#[test]
fn typed_colours_stay_in_classic_and_follow_the_theme_elsewhere() {
    let own: gpui_kit::Hsla = gpui_kit::rgb_static(0x1651b0).into();
    type Take = fn(gpui_kit::Hsla) -> gpui_kit::Hsla;
    let takes: [(&str, Take); 11] = [
        ("pointed", pointed),
        ("button_pointed", button_pointed),
        ("switched", switched),
        ("chosen", chosen),
        ("related", related),
        ("wrong", wrong),
        ("wrong_line", wrong_line),
        ("keyed", keyed),
        ("column_grip", column_grip),
        ("sheet", sheet),
        ("rule", rule),
    ];
    themes(|_| {
        for (name, take) in takes {
            assert_eq!(take(own), own, "{name}");
        }
    });
    let drawn = |theme: &str| noshape_theme::scoped(noshape_theme::shipped(theme).unwrap(), || takes.map(|(_, take)| take(own)));
    for ((name, _), (light, dark)) in takes.into_iter().zip(drawn("light").into_iter().zip(drawn("dark"))) {
        assert!(light != own && dark != own, "{name}: {light:?} {dark:?}");
    }
}

/// Room typed into a screen is drawn as typed in every shipped theme, and stays so for what takes room away.
#[test]
fn typed_room_is_the_themes_steps() {
    for name in ["light", "dark", "classic-light", "classic-dark"] {
        noshape_theme::scoped(noshape_theme::shipped(name).unwrap(), || {
            for own in [-7., -4., 0., 1., 3., 5.25, 8., 10., 14., 17., 23., 24., 90.] {
                assert_eq!(spaced(own), px(own), "{name}");
            }
        });
    }
}

#[test]
fn typed_shadows_and_lines_stay_in_classic_and_are_the_themes_in_the_new_look() {
    let typed = |y: f32, blur: f32, alpha: f32| vec![BoxShadow { color: hsla(0., 0., 0., alpha), offset: point(px(0.), px(y)), blur_radius: px(blur), spread_radius: px(0.), inset: false }];
    for name in ["classic-light", "classic-dark"] {
        noshape_theme::scoped(noshape_theme::shipped(name).unwrap(), || {
            assert_eq!([control_shadow(1., 3., 0.2), popup_shadow(6., 12., 0.18), dialog_shadow(5., 10., 0.2)], [typed(1., 3., 0.2), typed(6., 12., 0.18), typed(5., 10., 0.2)], "{name}");
            assert_eq!(Some(small_shadow()), div().shadow_sm().style().box_shadow.clone(), "{name}");
            assert_eq!(Some(menu_shadow()), div().shadow_md().style().box_shadow.clone(), "{name}");
            assert_eq!(Some(large_shadow()), div().shadow_lg().style().box_shadow.clone(), "{name}");
        });
    }
    for name in ["light", "dark"] {
        noshape_theme::scoped(noshape_theme::shipped(name).unwrap(), || {
            assert_eq!([control_shadow(1., 3., 0.2), popup_shadow(6., 12., 0.18), dialog_shadow(5., 10., 0.2)], [shadow(|s| &s.control), shadow(|s| &s.popup), shadow(|s| &s.dialog)], "{name}");
        });
    }
    for name in ["light", "dark", "classic-light", "classic-dark"] {
        noshape_theme::scoped(noshape_theme::shipped(name).unwrap(), || assert_eq!([13., 18., 21.].map(text_line), [px(13.), px(18.), px(21.)], "{name}"));
    }
}
