use crate::{Button, Glyph, apart, apart_across, apart_down, between, field, floating, glyph, layers, line, medium, paint, shadow, spaced, t};
use gpui_kit::component::button::{ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{AbsoluteLength, AnyElement, BoxShadow, DefiniteLength, Div, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement, Length, ParentElement, Pixels, Point, Stateful, StatefulInteractiveElement as _, Styled, div, point, px, relative};
use noshape_theme::{Color, FieldLabel, FieldStyle, MarkStyle, TabStyle};
use std::cell::Cell;

thread_local! {
    static ON_TINT: Cell<bool> = const { Cell::new(false) };
}

/// Draws `what`, which stands on the colour of an error while `tinted`: its fields get the panel's own surface there.
pub fn on_tint<R>(tinted: bool, what: impl FnOnce() -> R) -> R {
    let before = ON_TINT.replace(tinted && floating());
    let drawn = what();
    ON_TINT.set(before);
    drawn
}

/// Whether what is drawn now stands on the colour of an error ([`on_tint`]).
pub fn tinted() -> bool {
    ON_TINT.get()
}

/// The fill of a field at rest.
pub fn field_fill() -> Color {
    let t = t();
    if ON_TINT.get() { t.surface.panel } else { t.surface.control }
}

/// The fill of a button that stands among the fields, at rest.
pub fn button_fill() -> Color {
    let t = t();
    if ON_TINT.get() { t.surface.panel } else { t.button.secondary }
}

/// A feature dialog's frame.
pub fn form(frame: Stateful<Div>) -> Stateful<Div> {
    let t = t();
    frame.max_h(px(t.form.max_height)).min_h_0().rounded(px(t.form.radius)).bg(paint(t.form.fill)).text_color(paint(t.text.primary)).shadow(layers(&t.form.shadow))
}

/// The corners and shadow of a dialog that lays itself out; its rows share the space between them.
pub fn form_edge<E: Styled + InteractiveElement>(frame: E) -> E {
    form_edge_look(frame.shares_rows())
}

/// [`form_edge`] for a window's own dialog, whose rows share the space in a column of their own.
pub fn form_edge_look<E: Styled>(frame: E) -> E {
    let t = t();
    let frame = frame.shadow(layers(&t.form.shadow));
    if floating() { frame.rounded(px(t.form.radius)).border_color(gpui_kit::transparent_black()) } else { frame }
}

/// A modal's outline on a floating dialog that can stand over a page of its own colour, where dark themes' shadows
/// don't show. Added last, so it lies over the dialog's rows; Classic has none.
pub fn form_outline<E: ParentElement>(dialog: E) -> E {
    if !floating() {
        return dialog;
    }
    let t = t();
    dialog.child(div().debug_selector(|| "form-outline".into()).absolute().inset_0().rounded(px(t.form.radius)).border(px(t.size.border)).border_color(paint(t.modal.line)))
}

/// What a floating dialog is filled with.
pub fn form_fill() -> Hsla {
    paint(t().form.fill)
}

/// [`form_fill`] for a box whose own fill stays light in Classic's dark mode too.
pub fn form_ground(own: Hsla) -> Hsla {
    if floating() { form_fill() } else { own }
}

/// The room for the settings of a [`narrow_form`] with a long name: as wide as a feature's dialog, `own` px in Classic.
pub fn feature_room(own: f32) -> f32 {
    let look = &t().form;
    if floating() { look.width - 2. * look.pad } else { own }
}

/// [`form_edge`] for a narrow dialog whose rows run to its edges at `width`: themes with room beside the settings add
/// it around the rows. Its header is a [`narrow_header`], its fields' own room an [`inset`].
pub fn narrow_form<E: Styled + InteractiveElement>(frame: E, width: f32) -> E {
    let frame = form_edge(frame);
    if !floating() {
        return frame.w(px(width));
    }
    let look = &t().form;
    frame.w(px(width + 2. * look.pad)).px(px(look.pad)).pb(px(look.bottom))
}

/// [`form_edge`] for a panel of rows that run to its edges.
pub fn list_form<E: Styled + InteractiveElement>(frame: E) -> E {
    let frame = form_edge(frame);
    if floating() { frame.pb(px(t().form.gap)) } else { frame }
}

/// The ✕ of a [`list_header`]; `own` is its room in Classic.
pub fn list_close(cell: Stateful<Div>, own: f32) -> Stateful<Div> {
    if floating() { cancel_box(cell, false) } else { cell.px(px(own)) }
}

/// The ✕ of a panel or a row that Classic draws as a bare mark: a small square button.
pub fn close_box(cell: Stateful<Div>) -> Stateful<Div> {
    if !floating() {
        return cell;
    }
    let hover = paint(t().state.hover);
    crate::icon_square(cell, 0., 0.).flex().flex_none().items_center().justify_center().hover(move |d| d.bg(hover))
}

/// A framed list in a dialog without room beside its rows: its rows' fills stand as far from its line above and below as
/// beside. [`framed_height`] is its height.
pub fn framed_inset<E: Styled>(list: E) -> E {
    if floating() { list.mx(px(t().form.pad)).py(px(framed_room())) } else { list }
}

/// The height of a [`framed_inset`] list that shows `rows` px of its rows.
pub fn framed_height(rows: f32) -> f32 {
    let line = 2. * t().size.border;
    if floating() { rows + line + 2. * framed_room() } else { rows + line }
}

fn framed_room() -> f32 {
    t().row.side - f32::from(crate::apart(0.))
}

/// A [`narrow_form`] that opens over a screen with a shadow of its own.
pub fn narrow_popup<E: Styled + InteractiveElement>(frame: E, width: f32) -> E {
    if floating() { narrow_form(frame, width) } else { frame.shares_rows().w(px(width)) }
}

/// The [`narrow_popup`] of a configuration's input: room for the five kinds of a variable, and as much under the last
/// field as beside it.
pub fn input_popup<E: Styled + InteractiveElement>(frame: E) -> E {
    if !floating() {
        return narrow_popup(frame, 220.);
    }
    let t = t();
    narrow_popup(frame, 256.).pb(px(t.form.pad - t.space.xxs))
}

/// The bar at the top or the bottom of a card with a list between them.
pub fn popup_bar<E: Styled>(bar: E) -> E {
    let look = &t().form;
    if floating() { bar.h(px(look.header.height)).py(px(0.)).px(px(look.pad)) } else { bar }
}

/// The [`form_header`] of a [`narrow_form`], from edge to edge.
pub fn narrow_header() -> Div {
    let header = form_header();
    if floating() { header.mx(px(-t().form.pad)) } else { header }
}

/// A dialog of `width` whose rows keep `own` px beside them: themes with more room beside the settings add the rest.
/// Its header goes from edge to edge by [`padded_header`].
pub fn padded<E: Styled>(frame: E, width: f32, own: f32) -> E {
    let more = side_room(own) - own;
    let frame = frame.w(px(width + 2. * more));
    if floating() { frame.px(px(more)) } else { frame }
}

/// Beside a row of a [`padded`] dialog of `pad` px that has `own` there in Classic, in line with the rest.
pub fn padded_side(own: f32, pad: f32) -> f32 {
    if floating() { pad } else { own }
}

/// A row with a picture in a [`padded`] dialog whose rows keep `own` px beside themselves in Classic: with `pick` the whole
/// row is one click.
pub fn picture_row(row: Stateful<Div>, own: f32, pick: bool) -> Stateful<Div> {
    if !floating() {
        return row;
    }
    let row = row.h(px(t().size.xl.height));
    if !pick {
        return row;
    }
    crate::answering(crate::list_row(row), false).mx(px(own)).px(px(t().space.xs)).cursor_pointer()
}

/// The last row of a group in a [`padded`] dialog: its line ends in line with the settings, not at the dialog's edge.
pub fn padded_last(row: Div, own: f32) -> Div {
    if floating() { row.mx(px(own)) } else { row.px(px(own)) }
}

/// The header of a [`padded`] dialog with the same `own`.
pub fn padded_header(header: Div, own: f32) -> Div {
    if floating() { header.mx(px(own - side_room(own))) } else { header }
}

/// The name in a dialog's header: a long one takes a second line beside the buttons, as high as they are.
pub fn form_title<E: Styled>(name: E) -> E {
    let name = name.flex_1();
    if !floating() {
        return name;
    }
    name_beside(name, px(t().form.header.gap)).line_height(crate::text_line(18.)).line_clamp(2).text_ellipsis()
}

/// [`form_title`] of a dialog that cuts a long name short in Classic.
pub fn cut_title<E: Styled>(name: E) -> E {
    let name = form_title(name);
    if floating() { name } else { name.truncate() }
}

/// The name in a [`list_header`]; Classic sets it `left` px in, at `size` and `weight`.
pub fn header_name(name: Div, left: f32, size: f32, weight: FontWeight) -> Div {
    if floating() { form_title(name) } else { name.flex_1().pl(px(left)).text_size(px(size)).font_weight(weight) }
}

/// [`list_header`] in a dialog that keeps `side` px around everything it holds: its name starts where the dialog's texts do.
pub fn inner_header(header: Div, side: f32) -> Div {
    if floating() { list_header(header).mx(px(-side)).mt(px(-side)).pl(px(side) + text_inset()) } else { header }
}

/// The height of a field for a few lines of text: two of the others.
pub fn two_fields(own: f32) -> Pixels {
    px(if floating() { 2. * t().size.control } else { own })
}

/// The height of a [`narrow_form`]'s row that holds a dropdown.
pub fn select_height(own: f32) -> Pixels {
    px(if floating() { t().size.control } else { own })
}

/// A [`narrow_form`]'s header that has its own height and text: themes with one header for all dialogs give it theirs.
pub fn own_header(header: Div) -> Div {
    if floating() { list_header(header).mx(px(-t().form.pad)) } else { header }
}

/// [`own_header`] for a [`list_form`].
pub fn list_header(header: Div) -> Div {
    let header = header.row_break().joined();
    if !floating() {
        return header;
    }
    let look = &t().form.header;
    header
        .h(px(look.height))
        .pt(header_top())
        .pl(px(look.left))
        .pr(px(look.right))
        .gap(px(look.gap))
        .border_color(paint(look.line))
        .bg(paint(look.fill))
        .text_size(px(look.size))
        .font_weight(FontWeight(look.weight))
}

/// The room above a header's content as wide as the line under it, so that its keys stand as far from the top as from the
/// side.
pub(crate) fn header_top() -> Pixels {
    px(if floating() { t().size.border } else { 0. })
}

/// The small button at the end of a dialog's header, as far from the side as from the top: beside the dialog's corner.
pub fn header_end<E: Styled>(button: E) -> E {
    if !floating() {
        return button;
    }
    button.mr(px(corner_room(0.) - t().form.header.right))
}

/// The room between a panel's edges and a small button in its corner.
pub fn corner_room(own: f32) -> f32 {
    if floating() { t().form.radius - t().size.sm.radius } else { own }
}

/// The room a [`narrow_form`]'s field keeps beside itself, where the dialog has none.
pub fn inset(own: f32) -> Pixels {
    px(if floating() { 0. } else { own })
}

/// The room beside the text of a field that has `own` there in Classic, beside its line.
pub fn field_room(own: f32) -> f32 {
    if floating() { t().form.pad - t().size.border } else { own }
}

/// The tick Classic draws at the end of a folded-out group's line; the new look has the line alone.
pub fn group_tick(tick: Div) -> Div {
    if floating() { tick.invisible() } else { tick }
}

/// How much further in than a button or a field bare text stands: titles, names over fields, notes.
pub fn text_inset() -> Pixels {
    px(t().form.text_inset)
}

/// A setting that lights up as a whole ([`crate::toggle`], [`crate::fold_row`]) in a [`form_body`] or a list `gap` px
/// apart: right after another one it keeps the room between two buttons, not between two settings.
pub fn form_item(row: AnyElement, gap: f32, after: bool, before: bool) -> AnyElement {
    if !floating() {
        return row;
    }
    let (joined, own) = (px(-gap), -apart(0.));
    // Not `flex_none`: taffy counts a stiff item with a negative margin as less than nothing in the height of its box.
    div().w_full().mt(if after { joined } else { own }).when(!before, |d| d.mb(own)).child(row).into_any_element()
}

/// The settings of one item of a list, as far apart as the dialog's.
pub fn item_settings<E: Styled>(item: E) -> E {
    if floating() { item.gap(px(t().form.gap)) } else { item }
}

/// Beside the title of a box with a line that keeps `pad` px around what it holds: as far in as the name over a field.
pub fn box_title_side(own: f32, pad: f32) -> Pixels {
    px(if floating() { t().form.text_inset - t().size.border - pad } else { own })
}

/// The room beside the settings of a dialog that has `own` there.
pub fn side_room(own: f32) -> f32 {
    if floating() { t().form.pad } else { own }
}

/// How far from a dialog's edge a scroll bar `width` px wide stands: in the middle of the room beside the fields, `own` in Classic.
pub fn beside_fields(own: f32, width: f32) -> Pixels {
    px(if floating() { (side_room(0.) - width) / 2. } else { own })
}

/// The room beside a line of text in a dialog whose fields have [`side_room`] there; Classic's `own`.
pub fn text_side(own: f32) -> f32 {
    if floating() { t().form.pad + t().form.text_inset } else { own }
}

/// The empty room at the side of a sign: moved out by it, the sign's drawing starts in line with the text above.
pub fn sign_room() -> Pixels {
    px(if floating() { t().space.xs } else { 0. })
}

/// Where a line without a name starts whose field follows a sign `size` px wide: the field stands in line with the others,
/// the sign before it.
pub fn sign_before(size: f32) -> Pixels {
    px(if floating() { -size - t().space.xs } else { 0. })
}

/// The width of a dialog, `width` px where it has `own` px beside its settings: what [`side_room`] adds makes it wider.
pub fn roomy_width(width: f32, own: f32) -> f32 {
    width + 2. * (side_room(own) - own)
}

/// Around a row that keeps `own` px beside itself where a dialog's settings have [`side_room`].
pub fn room_beside<E: Styled>(row: E, own: f32) -> E {
    if floating() { row.px(px(t().form.pad - own)) } else { row }
}

/// Between a sign and the text beside it, `own` px in Classic.
pub fn between_words(own: f32) -> Pixels {
    if floating() { px(t().space.sm) } else { between(own) }
}

/// Between a setting's name and the field beside it, `own` px in Classic.
pub fn after_name(own: f32) -> Pixels {
    if floating() { name_gap() } else { between(own) }
}

/// [`after_name`] on a page, where Classic has [`crate::room`].
pub fn after_page_name(own: f32) -> Pixels {
    if floating() { name_gap() } else { crate::room(own) }
}

/// The room between the settings of a dialog that has `own` there.
pub fn row_gap(own: f32) -> f32 {
    if floating() { t().form.gap } else { own }
}

/// The left edge of a dialog where a feature dialog opens, `own` in Classic.
pub fn form_left(own: f32) -> f32 {
    if floating() { own + t().form.left } else { own }
}

/// The rows of a [`narrow_form`] that stands beside a feature dialog: as wide as the feature dialog's.
pub fn card_width(own: f32) -> f32 {
    if floating() { t().form.width - 2. * t().form.pad } else { own }
}

/// Where a dialog that opens like a feature dialog starts under the toolbar.
pub fn form_top() -> Pixels {
    px(t().form.top)
}

/// How wide a [`narrow_form`]'s row is: `own`, or the whole room where all settings are equally wide.
pub fn row_width(own: f32) -> gpui_kit::DefiniteLength {
    if floating() { gpui_kit::relative(1.) } else { px(own).into() }
}

/// Around a [`row_width`] row with an icon at its end: it takes the room the icon leaves.
pub fn beside_icon(row: Div) -> Div {
    if floating() { row.flex_1().min_w_0() } else { row }
}

/// A line of such a row and its icon: a button as high as the field, in line with it under the name.
pub fn icon_beside(line: Div) -> Div {
    let line = line.joined();
    if floating() { line.items_end().gap(px(t().space.xs)) } else { line }
}

/// An icon at such a line's end: a cell of 26 px with `own` corners in Classic, as high and as round as the field in the
/// new look.
pub fn field_button<E: Styled>(button: E, own: f32) -> E {
    let step = &t().size.md;
    let (size, corner) = if floating() { (step.height, step.radius) } else { (26., own) };
    button.flex().flex_none().items_center().justify_center().size(px(size)).rounded(px(corner))
}

/// How wide a [`narrow_form`] of `width` is, for a dialog that pads its rows itself.
pub fn dialog_width(width: f32) -> Pixels {
    px(if floating() { width + 2. * t().form.pad } else { width })
}

/// The name of a group of settings in a dialog that lays itself out.
pub fn group_label() -> Div {
    form_label().pt(px(t().space.xs))
}

/// Where a feature dialog opens in the graphics area.
pub fn form_place() -> Point<Pixels> {
    let look = &t().form;
    point(px(look.left), px(look.top))
}

/// The same place from the window's corner, for a dialog the window itself draws beside the list.
pub fn form_place_in_window() -> Point<Pixels> {
    let (shell, look) = (&t().shell, &t().form);
    point(px(shell.rail + shell.list + look.left), px(shell.navbar + shell.toolbar + look.top))
}

/// Where a dialog of the page opens: beside a list that ends at `list`, level with it, below the tools (`top` in Classic).
pub fn page_dialog_place(list: f32, top: f32) -> Point<Pixels> {
    let t = t();
    if floating() { point(px(list + t.form.left), px(t.shell.toolbar + t.form.top)) } else { point(px(list), px(top)) }
}

/// The height of such a dialog's settings, `own` at most: in a small window they end above the tabs and scroll.
pub fn page_dialog_room(own: f32, window: &gpui_kit::Window) -> Pixels {
    if !floating() {
        return crate::text_line(own);
    }
    let t = t();
    let taken = t.shell.navbar + t.shell.toolbar + t.form.top + t.size.xl.height + crate::page_end();
    px(own).min(window.viewport_size().height - px(taken))
}

/// The height of such a dialog with its header, `own` at most.
pub fn page_dialog_height(own: f32, window: &gpui_kit::Window) -> Pixels {
    let own_height = crate::text_line(own);
    if floating() { own_height.min(page_dialog_room(own, window) + px(t().size.xl.height)) } else { own_height }
}

/// The width of a dialog as wide as its table, `own` at most: in a small window it ends as far from the edge as it starts
/// from the list, and the table scrolls. `area` is the graphics area's width.
pub fn form_width(own: Pixels, area: f64) -> Pixels {
    if floating() { own.min(px(area as f32) - form_place().x - px(t().form.left)) } else { own }
}

/// Puts a dialog where feature dialogs open; `left` and `top` are its own place under docked panels.
pub fn form_placed<E: Styled>(frame: E, left: f32, top: f32) -> E {
    let at = if floating() { form_place() } else { point(px(left), px(top)) };
    frame.absolute().left(at.x).top(at.y)
}

/// The dialogs of a page: `dialog` at `left` and `top`, no taller than the room down to
/// the page's end wherever it was dragged; its settings scroll. Its parent is a [`form_layer`].
pub fn form_held(dialog: Div, left: Pixels, top: Pixels) -> Div {
    if !floating() {
        return dialog.absolute().left(left).top(top);
    }
    let first = form_place().y;
    let room = div().absolute().left_0().top(first).bottom_0().w_0();
    room.child(dialog.absolute().left(left).top(top - first).flex().flex_col().max_h_full())
}

/// A picker that hangs from an area's top at `left`, no taller than the room above the tabs.
pub fn picker_held(picker: Stateful<Div>, left: Pixels) -> Div {
    if !floating() {
        return div().absolute().top(px(0.)).left(left).child(picker);
    }
    div().absolute().top_0().bottom_0().left(left).w_0().child(picker.absolute().top(px(0.)).left(px(0.)).max_h_full())
}

/// The height of a picker, `own` at most: in a small window it ends above the tabs.
pub fn picker_height(own: Pixels, window: &gpui_kit::Window) -> Pixels {
    if floating() { own.min(page_dialog_room(f32::MAX, window) + px(t().size.xl.height)) } else { own }
}

/// Whether the window is too low for a picker of `own` height.
pub fn picker_short(own: Pixels, window: &gpui_kit::Window) -> bool {
    picker_height(own, window) < own
}

/// Holds the [`form_held`] dialogs of an area: as tall as it, with no width, so nothing covers the graphics.
pub fn form_layer() -> Div {
    div().absolute().top_0().bottom_0().left_0().w_0()
}

/// Dialogs with a list or a stack of their own where feature dialogs open, no taller than the room above the tabs;
/// `left` and `top` are their own place under docked panels.
pub fn form_ended(dialog: impl IntoElement, left: f32, top: f32) -> Div {
    let held = div().absolute().child(dialog);
    if !floating() {
        return held.left(px(left)).top(px(top));
    }
    let at = form_place();
    div().absolute().left(at.x).top(at.y).right_0().bottom_0().child(held.left_0().top_0().max_h_full().flex().flex_col())
}

/// Between a dialog and the card that opens beside it: `own` in Classic, the gap between all cards in the new look.
pub fn card_gap(own: f32) -> Pixels {
    px(if floating() { t().shell.gap } else { own })
}

/// A dialog at `at` in the graphics area. In the new look one that is `held` moves up where the area ends before it does.
pub fn placed_dialog(dialog: Stateful<Div>, at: Point<Pixels>, held: bool) -> AnyElement {
    if !floating() || !held {
        return dialog.absolute().left(at.x).top(at.y).into_any_element();
    }
    let above = div().h(at.y).min_h_0();
    div().absolute().left(at.x).top_0().bottom_0().flex().flex_col().child(above).child(dialog.flex_none()).into_any_element()
}

/// The left edge of a panel beside the feature dialog, `own` where that dialog is 220 px wide at the area's left.
pub fn beside_form(own: f32) -> Pixels {
    let t = t();
    px(if floating() { own - 220. + t.form.left + t.form.width + t.shell.gap } else { own })
}

/// The left edge of a panel beside a dialog of `width` where the feature dialogs open, `own` in Classic.
pub fn beside_dialog(width: f32, own: f32) -> Pixels {
    if floating() { form_place().x + dialog_width(width) + px(t().shell.gap) } else { crate::spaced(own) }
}

/// A dropdown of one of a table's levels, e.g. a hole's type and size, with its name.
pub fn level_field(name: impl IntoElement, control: impl IntoElement) -> Div {
    let t = t();
    if labels_above() {
        return form_field(Some(name.into_any_element()), None, control, Vec::new());
    }
    let label = div().w(px(88.)).flex_none().pr(px(6.)).flex().justify_end().text_size(px(12.)).text_color(paint(t.form.level)).truncate().child(name);
    line(0.).w_full().pr(px(t.space.xs)).child(label).child(control)
}

/// Between two of them.
pub fn level_gap() -> f32 {
    if labels_above() { t().form.gap } else { 0. }
}

/// The height of a dialog with this much under its header.
pub fn form_height(body: f32) -> Pixels {
    px(t().form.header.height + body)
}

/// The dialog's name, ✓ and ✕.
pub fn form_header() -> Div {
    let look = &t().form.header;
    line(look.gap)
        .row_break()
        .joined()
        .flex_none()
        .h(px(look.height))
        .pt(header_top())
        .pl(px(look.left))
        .pr(px(look.right))
        .border_b(px(t().size.border))
        .border_color(paint(look.line))
        .bg(paint(look.fill))
        .text_size(px(look.size))
        .font_weight(FontWeight(look.weight))
}

/// ✓, paler and without a hover look while `blocked`.
pub fn form_accept(id: impl Into<ElementId>, icon: impl FnOnce() -> AnyElement, blocked: bool) -> Button {
    let look = &t().form.action;
    let mark = paint(look.accept_mark);
    let fills = if blocked { [look.accept_off; 3] } else { [look.accept, look.accept_hover, look.accept_pressed] };
    form_action(id, icon, Glyph::Check, mark, fills.map(paint)).when(blocked, |b| b.opacity(look.off_opacity))
}

/// ✕.
pub fn form_cancel(id: impl Into<ElementId>, icon: impl FnOnce() -> AnyElement) -> Button {
    let look = &t().form.action;
    form_action(id, icon, Glyph::Close, paint(look.cancel_mark), [look.cancel, look.cancel_hover, look.cancel_pressed].map(paint))
}

fn form_action(id: impl Into<ElementId>, icon: impl FnOnce() -> AnyElement, sign: Glyph, mark: Hsla, [fill, hover, pressed]: [Hsla; 3]) -> Button {
    let t = t();
    let look = &t.form.action;
    Button::new(id)
        .custom(ButtonCustomVariant::solid(fill, mark, hover, pressed, (fill, mark)))
        .p_0()
        .size(px(look.size))
        .rounded(px(look.radius))
        .child(match look.marks {
            MarkStyle::Icons => icon(),
            MarkStyle::Plain => glyph(sign, t.size.icon_small, mark).into_any_element(),
        })
}

/// ✓ of a dialog that draws it as a box of its own, around [`accept_sign`]; `lit` under the pointer.
pub fn accept_box(cell: Stateful<Div>, blocked: bool, lit: bool) -> Stateful<Div> {
    let look = &t().form.action;
    let hover = paint(look.accept_hover);
    action_box(cell, if blocked { look.accept_off } else { look.accept })
        .when(blocked, |d| d.opacity(look.off_opacity))
        .when(blocked && floating(), |d| d.hover(|d| d.cursor_default()))
        .when(!blocked && (lit || floating()), |d| d.hover(move |d| d.bg(hover)))
}

/// [`accept_box`] over a ✓ box whose Classic look its screen draws.
pub fn page_accept_box(cell: Stateful<Div>, blocked: bool) -> Stateful<Div> {
    if floating() { accept_box(cell, blocked, false) } else { cell }
}

/// [`cancel_box`] over a ✕ box whose Classic look its screen draws.
pub fn page_cancel_box(cell: Stateful<Div>) -> Stateful<Div> {
    if floating() { cancel_box(cell, false).opacity(1.) } else { cell }
}

/// ✕ of a dialog that draws it as a box of its own, around [`cancel_sign`]; `lit` under the pointer.
pub fn cancel_box(cell: Stateful<Div>, lit: bool) -> Stateful<Div> {
    let look = &t().form.action;
    let hover = paint(look.cancel_hover);
    action_box(cell, look.cancel).when(lit || floating(), |d| d.hover(move |d| d.bg(hover)))
}

fn action_box(cell: Stateful<Div>, fill: Color) -> Stateful<Div> {
    let look = &t().form.action;
    cell.size(px(look.size)).flex().flex_none().items_center().justify_center().rounded(px(look.radius)).bg(paint(fill))
}

pub fn accept_sign(icon: impl IntoElement) -> AnyElement {
    action_sign(icon, Glyph::Check, t().form.action.accept_mark)
}

pub fn cancel_sign(icon: impl IntoElement) -> AnyElement {
    action_sign(icon, Glyph::Close, t().form.action.cancel_mark)
}

fn action_sign(icon: impl IntoElement, sign: Glyph, mark: Color) -> AnyElement {
    let t = t();
    match t.form.action.marks {
        MarkStyle::Icons => icon.into_any_element(),
        MarkStyle::Plain => glyph(sign, t.size.icon_small, paint(mark)).into_any_element(),
    }
}

/// The settings between the header and the foot.
pub fn form_body(id: impl Into<ElementId>) -> Stateful<Div> {
    let look = &t().form;
    div().id(id).shares_rows().flex().flex_col().pt(crate::line_room(0.)).px(px(look.pad)).pb(px(look.bottom)).gap(px(look.gap))
}

/// Room under the last selection field, for themes that don't keep all settings equally far apart.
pub fn form_selection_gap() -> Option<AnyElement> {
    let gap = t().form.selection_gap;
    (gap > 0.).then(|| div().h(px(gap)).flex_none().into_any_element())
}

/// The choices of a [`form_tab`] row; ones that don't fit beside each other wrap.
pub fn form_tabs(tabs: impl IntoIterator<Item = Stateful<Div>>) -> Div {
    let t = t();
    let row = div().flex().flex_wrap().joined().w_full().min_w_0().children(tabs);
    match t.form.tabs {
        TabStyle::Underlined => row.items_center(),
        TabStyle::Segmented => {
            let track = if ON_TINT.get() { t.surface.panel } else { t.segment.track };
            row.min_h(px(t.size.control)).py(px(t.space.xxs)).px(px(t.space.xxs) - crate::apart(0.)).gap_y(px(t.size.item_gap)).rounded(px(t.radius.control)).bg(paint(track))
        }
    }
}

/// One choice of [`form_tabs`]: its text and an equal share of the row's spare room.
pub fn form_tab(tab: Stateful<Div>, taken: bool, name: impl IntoElement) -> Stateful<Div> {
    choice(tab, taken, true, name)
}

/// A [`form_tab`] one only reads, with a line of the colour `mark` around it.
pub fn read_tab(tab: Stateful<Div>, taken: bool, mark: Option<Hsla>, name: impl IntoElement) -> Stateful<Div> {
    let tab = choice(tab, taken, false, name).cursor_default();
    match mark {
        Some(mark) => tab.border(px(t().size.border)).border_color(mark),
        None => tab,
    }
}

/// A dialog's field one only reads: as high as the others, its text where a dropdown's is, with a line of the colour `mark` around it.
pub fn read_field(mark: Option<Hsla>) -> Div {
    let t = t();
    line(t.space.xs)
        .w_full()
        .h(px(t.size.control))
        .pl(px(t.select.left))
        .pr(px(t.select.right))
        .rounded(px(t.radius.control))
        .border(px(t.size.border))
        .border_color(mark.unwrap_or_else(gpui_kit::transparent_black))
        .bg(paint(field_fill()))
        .text_size(px(t.select.text))
        .text_color(paint(t.text.primary))
}

fn choice(tab: Stateful<Div>, taken: bool, free: bool, name: impl IntoElement) -> Stateful<Div> {
    let t = t();
    let tab = tab
        .flex()
        .flex_grow(1.)
        .flex_shrink_0()
        .min_w_0()
        .max_w_full()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .cursor_pointer()
        .text_size(px(t.font.size.label))
        .when(taken, |d| d.font_weight(medium()));
    let name = div().min_w_0().truncate().child(name);
    match t.form.tabs {
        TabStyle::Underlined => {
            let (color, line, thick) = if taken { (t.accent.text, t.accent.fill, t.size.focus_ring) } else { (t.text.primary, t.border.subtle, t.size.border) };
            tab.relative().px(px(t.space.xxs)).h(px(t.size.row)).text_color(paint(color)).child(div().absolute().left_0().right_0().bottom_0().h(px(thick)).bg(paint(line))).child(name)
        }
        TabStyle::Segmented => {
            let hover = paint(t.state.hover);
            apart_across(tab, 0.)
                .px(px(t.space.xs))
                .h(px(t.size.sm.height))
                .rounded(px(t.size.sm.radius))
                .text_color(paint(if taken { t.text.primary } else { t.text.secondary }))
                .when(taken, |d| d.bg(paint(if ON_TINT.get() { t.surface.control } else { t.segment.thumb })).shadow(shadow(|s| &s.control)))
                .when(!taken, |d| d.font_weight(medium()))
                .when(free && !taken, |d| d.hover(move |d| d.bg(hover)))
                .child(name)
        }
    }
}

/// Whether a setting's name stands above it.
pub fn labels_above() -> bool {
    t().field.label == FieldLabel::Stacked
}

/// A setting whose name stands above it: `after_name` (a fold arrow) beside the name, `aside` the small buttons right of
/// the control.
pub fn form_field(name: Option<AnyElement>, after_name: Option<AnyElement>, control: impl IntoElement, aside: Vec<AnyElement>) -> Div {
    let t = t();
    let named = name.is_some() || after_name.is_some();
    div()
        .form_row()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(label_gap()))
        .when(named, |d| d.child(line(0.).min_w_0().children(name.map(|n| form_label().child(n))).children(after_name)))
        .child(line(t.space.xs).w_full().child(div().flex_1().min_w_0().child(control)).children(aside))
}

/// The column a configuration's inputs stand in: as far apart as a dialog's settings.
pub fn config_column(column: Div) -> Div {
    let column = column.shares_rows();
    if floating() { column.gap(px(t().form.gap)) } else { column }
}

/// A setting's name above it.
pub fn form_label() -> Div {
    let t = t();
    let name = div().min_w_0().truncate().debug_selector(|| {
        // Each its own name, so that a test finds them all.
        static NAMES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        format!("form-label-{}", NAMES.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    });
    match t.field.label {
        FieldLabel::Inline => name,
        FieldLabel::Stacked => name.pl(text_inset()).line_height(px(label_line())).text_size(px(t.font.size.label)).font_weight(medium()).text_color(paint(t.text.faint)),
    }
}

fn label_line() -> f32 {
    let t = t();
    (t.font.size.label * t.font.line.normal).round()
}

/// Between a setting's name and its control.
pub fn label_gap() -> f32 {
    t().space.xs
}

/// The room between a setting's name and its field in a modal, `own` in Classic.
pub fn under_label(own: f32) -> Pixels {
    if floating() { px(label_gap()) } else { spaced(own) }
}

/// Puts a button beside a selection field level with its box, under the name.
pub fn beside_picks<E: Styled>(button: E) -> E {
    match t().field.label {
        FieldLabel::Inline => button,
        FieldLabel::Stacked => button.mt(px(label_line() + label_gap() + (t().size.control - t().form.side.size) / 2.)),
    }
}

/// The box around what a text, number or quantity field is typed into.
pub fn value_box(value: Stateful<Div>, focused: bool, error: bool) -> Stateful<Div> {
    let filled = t().field.style == FieldStyle::Filled;
    let value = field_box(value, focused, error, true);
    value.when(filled, |d| d.flex().flex_col().justify_center().h(px(t().size.control)).px(px(t().space.sm)))
}

/// The fill and line of a text field that draws its own frame; `None`: the text field's own.
pub fn field_frame() -> Option<(Hsla, Hsla)> {
    floating().then(|| (paint(t().surface.control), gpui_kit::transparent_black()))
}

/// The size of the arrow in a choice's field; `None`: the field's own arrow.
pub fn choice_arrow() -> Option<Pixels> {
    floating().then(|| px(t().space.sm + t().space.xxs))
}

/// A box on the scale whose content, laid out for its own height, stays in the middle.
fn on_step_middle<E: Styled>(mut field: E) -> E {
    let own = crate::own_height(&mut field);
    if own.is_none() {
        return on_least_step(field);
    }
    let mut field = crate::button_scale(field);
    let more = crate::own_height(&mut field).zip(own).map_or(0., |(now, own)| now - own);
    let style = field.style();
    let middle = style.display == Some(gpui_kit::Display::Flex) || style.padding.top.is_some();
    if middle || more <= 0. { field } else { field.pt(px(more / 2.)) }
}

/// A box as high as its content: at least a field's height, with the content in the middle. A column of lines keeps its height.
fn on_least_step<E: Styled>(mut field: E) -> E {
    let style = field.style();
    let row = style.display == Some(gpui_kit::Display::Flex);
    if row && style.flex_direction == Some(gpui_kit::FlexDirection::Column) {
        return field;
    }
    let field = if row { field.items_center() } else { field.flex().flex_col().justify_center() };
    crate::button_scale(field.min_h(px(t().size.md.height)))
}

/// The box of an input whose outline or underline `field` already has: themes with filled fields fill it instead, and
/// outline it only while its line has a colour (the keyboard's, an error's). Text on an underline moves to the middle. A tint of its own stays, white doesn't.
pub fn input_box<E: Styled>(mut field: E) -> E {
    let t = t();
    if t.field.style == FieldStyle::Underlined {
        return field;
    }
    let style = field.style();
    let line = style.border_color.filter(|line| line.s > 0.25);
    let white = gpui_kit::Fill::from(gpui_kit::rgb(0xffffff));
    let tinted = line.is_some() && style.background.as_ref().is_some_and(|own| *own != white);
    let little = |side: Option<DefiniteLength>| match side {
        None => true,
        Some(DefiniteLength::Absolute(AbsoluteLength::Pixels(own))) => own > px(0.) && own < px(t.space.xs),
        Some(_) => false,
    };
    let (tight, tight_end) = (little(style.padding.left), little(style.padding.right));
    let low = style.align_items == Some(gpui_kit::AlignItems::FlexEnd);
    let joined_right = style.corner_radii.top_left.is_some() && style.corner_radii.top_right.is_none();
    let radius = px(t.radius.control);
    let field = if joined_right { field.rounded_l(radius) } else { field.rounded(radius) };
    let field = if low { field.items_center() } else { field };
    let field = on_step_middle(field);
    let field = if tinted { field } else { field.bg(paint(field_fill())) };
    let field = if tight { field.pl(px(t.space.xs)) } else { field };
    let field = if tight_end { field.pr(px(t.space.xs)) } else { field };
    let field = value_ink(field);
    field.border(px(t.size.border)).border_color(line.unwrap_or_else(gpui_kit::transparent_black))
}

/// What is typed or picked in a field has the colour of text, never a label's grey: that is a placeholder's.
fn value_ink<E: Styled>(mut field: E) -> E {
    let t = t();
    let own = field.style().text.color;
    if own.is_none_or(|own| own == paint(t.text.secondary) || own == paint(t.text.label)) { field.text_color(paint(t.text.primary)) } else { field }
}

/// One of a number field's two [`field_arrows`].
pub fn field_arrow(cell: Stateful<Div>, arrow: impl IntoElement) -> Stateful<Div> {
    let t = t();
    let cell = cell.flex_none().size(px(t.size.xs.height)).rounded(px(t.radius.small));
    crate::answering(cell.flex().items_center().justify_center().cursor_pointer().child(arrow), false)
}

/// A number field's two arrows, up and down, side by side at its right end. What they stand in is as high as the field,
/// whose text keeps [`field_arrows_room`] free.
pub fn field_arrows(arrows: [Stateful<Div>; 2]) -> Div {
    let t = t();
    let top = (t.size.control - t.size.xs.height) / 2.;
    div().absolute().right(px(t.space.xs)).top(px(top)).flex().joined().gap(px(t.space.xxs)).children(arrows)
}

/// The room of a number field's two [`field_arrow`]s.
pub fn field_arrows_room() -> Pixels {
    let t = t();
    px(t.space.xs + 2. * t.size.xs.height + t.space.xxs)
}

/// Beside what is typed in an [`input_box`], so that it starts where a dropdown's value does.
pub fn typed_side(own: f32) -> Pixels {
    let t = t();
    px(if floating() { t.select.left - t.space.xs } else { own })
}

/// After what is typed where the list's arrow follows it: the arrow brings its own room.
pub fn typed_end(own: f32) -> Pixels {
    px(if floating() { t().space.xxs } else { own })
}

/// An [`input_box`] around what one types, its line in the keyboard's colour while the keyboard is in it.
pub fn typing_box<E: Styled>(field: E, focused: bool) -> E {
    let field = input_box(field);
    if floating() && focused { field.border_color(paint(t().border.focus)) } else { field }
}

/// Beside what is typed in every text field of the library: in one that draws its own box, and in one that stands in ours.
pub fn typed_sides() -> [Pixels; 2] {
    [px(t().select.left), typed_side(0.)]
}

/// Beside what is typed where only the box's line stands before it: as a dropdown's value.
pub fn field_side(own: f32) -> Pixels {
    px(if floating() { t().select.left } else { own })
}

/// Before a value that can only be read, in a column of fields: it starts where the fields' values do.
pub fn value_side(own: f32) -> Pixels {
    if floating() { field_side(own) + px(t().size.border) } else { px(own) }
}

/// A column's title in a table whose cells' text starts at [`field_side`]: over that text, in the middle in Classic.
pub fn column_title<E: Styled>(cell: E) -> E {
    if floating() { cell.justify_start().px(field_side(0.)) } else { cell.justify_center() }
}

/// What stands alone in a table's cell, a check box: under its [`column_title`], in the middle in Classic.
pub fn column_mark<E: Styled>(cell: E) -> E {
    if floating() { cell.justify_start() } else { cell.justify_center() }
}

/// The content of an [`input_box`] that paints a ground of its own: up to the box's line, its text where a dropdown's is.
pub fn field_inside<E: Styled>(content: E) -> E {
    let t = t();
    if floating() { content.pl(px(t.select.left)).rounded(px(t.radius.control - t.size.border)) } else { content }
}

/// The room an [`input_box`] leaves beside a [`field_inside`], `own` in Classic.
pub fn outside_field(own: f32) -> Pixels {
    px(if floating() { 0. } else { own })
}

/// A button with a field's fill, under the pointer as a dropdown.
fn field_answer(button: Button) -> Button {
    let (t, own) = (t(), field_fill());
    button.answer(paint(t.select.hover.over(own)), paint(t.state.pressed.over(own)))
}

/// A button that shows a chosen value, before its [`input_box`]: the value starts where a dropdown's does, and it is as high
/// as every field unless it has a height of its own. One no wider than a sign keeps the box's own room.
pub fn choice_value(button: Button) -> Button {
    let t = t();
    let mut button = if floating() { field_answer(button).label_size(typed_size(0.)) } else { button };
    if floating() && button.style().size.height.is_none() {
        button = button.h(px(t.size.control));
    }
    let narrow = match button.style().size.width {
        Some(Length::Definite(DefiniteLength::Absolute(AbsoluteLength::Pixels(width)))) => width < px(96.),
        _ => false,
    };
    if !floating() || narrow {
        return button;
    }
    button.pl(px(t.select.left)).pr(px(t.select.right - t.size.border))
}

/// The text of a [`choice_value`]: a long one ends in "…", with room before the arrow.
pub fn choice_name(name: Div) -> Div {
    name.min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis().pr(px(t().space.xs))
}

/// A [`choice_value`] whose value is a word in a narrow box too.
pub fn choice_word(button: Button) -> Button {
    let t = t();
    let button = choice_value(button);
    if floating() { button.pl(px(t.select.left)).pr(px(t.select.right - t.size.border)) } else { button }
}

/// An [`input_box`] in a row of them: all as high, with text of one size.
pub fn line_box<E: Styled>(mut field: E) -> E {
    if !floating() {
        return input_box(field);
    }
    let style = field.style();
    style.size.height = None;
    style.min_size.height = None;
    line_height(input_box(field)).text_size(typed_size(0.))
}

/// An [`input_box`] whose screen draws the chosen value itself: the value starts where a dropdown's does, whatever room
/// Classic leaves beside it.
pub fn choice_box<E: Styled>(field: E) -> E {
    let field = input_box(field);
    if !floating() {
        return field;
    }
    let t = t();
    field.pl(px(t.select.left)).pr(px(t.select.right - t.size.border)).gap(px(t.space.sm))
}

/// The size of the sign before a [`choice_box`]'s value, `own` in Classic.
pub fn field_sign(own: f32) -> f32 {
    if floating() { t().glyph.lg } else { own }
}

/// The height of a row of a [`line_box`] and its name.
pub fn line_row(own: f32) -> f32 {
    let t = t();
    if floating() { t.size.control + t.form.gap } else { own }
}

/// The height of a library form's row, `own` in Classic, whose rows stand [`inset`] apart.
pub fn library_row(own: f32) -> Pixels {
    if floating() { px(line_row(own)) } else { crate::md(own) }
}

/// The name before a library form's field, `own` px wide in Classic, in a row that keeps [`after_name`] between its parts.
pub fn library_name(own: f32) -> Div {
    let name = div().ml(text_inset());
    if floating() { name.flex_1().min_w_0().truncate() } else { name.flex_none().w(crate::text_width(own)) }
}

/// The box of a library form's field that has one value only: its text and arrow stand where a dropdown's do.
pub fn library_value(field: Div, own: f32) -> Div {
    if floating() { field.pl(px(t().select.left)).pr(px(t().select.right)) } else { field.px(crate::spaced(own)) }
}

/// A field over a column that fills its room: only as high as itself.
pub fn stiff_field(field: AnyElement) -> AnyElement {
    if floating() { div().flex().flex_none().w_full().child(field).into_any_element() } else { field }
}

/// Around a library form's picture: in the middle, `own` px in from the left in Classic.
pub fn library_picture(own: f32) -> Div {
    if floating() { div().flex().justify_center() } else { div().pl(crate::spaced(own)) }
}

/// A button beside a [`line_box`], as high.
pub fn line_height<E: Styled>(button: E) -> E {
    let size = &t().size;
    if floating() { crate::on_scale(button.h(px(size.md.height)), &[&size.md]) } else { button }
}

/// A button or dropdown that Classic outlines: an [`input_box`] where fields are filled.
pub fn outlined(button: Button) -> Button {
    if floating() { input_box(field_answer(button.ghost())).label_size(typed_size(0.)) } else { button.outline() }
}

/// An [`outlined`] button that holds only a word, with a button's room beside it.
pub fn outlined_word(button: Button) -> Button {
    let button = outlined(button);
    if floating() { button.px(px(t().space.md)) } else { button }
}

/// An [`outlined`] button that opens a list: its word begins where a dropdown's value does.
pub fn outlined_pick(button: Button) -> Button {
    let button = outlined(button);
    if floating() { button.pl(px(t().select.left)).pr(px(t().select.right)) } else { button }
}

/// A button of the kit's as high as a field, whose own corner is a lower button's.
pub fn tall_button(button: Button) -> Button {
    if floating() { button.rounded(px(t().radius.control)) } else { button }
}

/// [`crate::pane_picks`] in a column of [`line_box`]es.
pub fn line_picks<E: Styled>(field: E, active: bool) -> E {
    let field = crate::pane_picks(field, active);
    if floating() { line_height(field).text_size(typed_size(0.)) } else { field }
}

/// The line between two groups of a list, with a sign in its middle that says how they belong together: where the list is
/// a card, only the sign.
pub fn group_sign<E: Styled>(line: E) -> E {
    if floating() { line.bg(gpui_kit::transparent_black()).border(px(0.)).text_color(paint(t().text.secondary)) } else { line }
}

/// A line of such a list, which Classic tints.
pub fn untinted<E: Styled>(line: E) -> E {
    if floating() { line.bg(gpui_kit::transparent_black()) } else { line }
}

/// A strip of a card with a line at its edge, `room` px left and right: where lines keep the card's margin, the room is
/// outside the line.
pub fn lined_strip<E: Styled>(strip: E, room: f32) -> E {
    if floating() { strip.mx(px(room)) } else { strip.px(px(room)) }
}

/// The [`line_box`] around a text field, which stands in its middle.
pub fn line_field(field: Div) -> Div {
    let field = line_box(field);
    if floating() { field.flex().flex_col().justify_center() } else { field }
}

/// The height of a row of one setting, name beside field: the field of a feature dialog and the room to the next.
pub fn setting_row(own: f32) -> f32 {
    let t = t();
    if floating() { t.size.control + t.form.gap } else { own }
}

/// [`setting_row`] around a switch, higher where its name takes two lines.
pub fn setting_row_of<E: Styled>(row: E, own: f32) -> E {
    if floating() { row.min_h(px(setting_row(own))) } else { row.h(px(own)) }
}

/// The least room between a name and the field, dropdown, button or switch beside it (docs/DESIGN.md "Names beside fields").
pub fn name_gap() -> Pixels {
    px(t().form.name_gap)
}

/// Keeps [`name_gap`] free after a name whose row already leaves `gap` between its parts: a name that is too long is cut or
/// wraps before it.
pub fn name_beside<E: Styled>(name: E, gap: impl Into<Pixels>) -> E {
    if floating() { name.min_w_0().mr((name_gap() - gap.into()).max(px(0.))) } else { name }
}

/// A name in a row that holds two lines of it: a long one wraps there.
pub fn row_name(name: impl IntoElement) -> AnyElement {
    if floating() { div().min_w_0().line_height(crate::text_line(16.)).child(name).into_any_element() } else { name.into_any_element() }
}

/// The name in a row with a field: it takes the room [`setting_field`] leaves it, and ends in "…" where that is too
/// little ([`cut_name`]).
pub fn setting_name<E: Styled>(own: E) -> E {
    if floating() { name_beside(own.w_auto().flex_1(), px(0.)).truncate() } else { own }
}

/// What stands beside a [`setting_name`], be it one field, a list or several parts: `form.field-share` of the row, so that
/// the fields of a panel start in one line (docs/DESIGN.md "Names beside fields").
pub fn setting_field<E: Styled>(own: E) -> E {
    if floating() { own.flex_none().w(relative(t().form.field_share)).min_w_0() } else { own }
}

/// A [`setting_field`] around a field that keeps a size of its own in Classic.
pub fn field_beside(field: impl IntoElement) -> AnyElement {
    if floating() { setting_field(div()).child(field).into_any_element() } else { field.into_any_element() }
}

/// A row of a studio's Configurations box, the same in every studio: the input's name with its `mark`, then its field.
pub fn config_box_row(name: Div, mark: Option<AnyElement>, field: Div) -> Div {
    let names = setting_name(div().flex().items_center().gap(px(t().space.xs)).pl(text_inset())).child(name.min_w_0().truncate()).children(mark);
    div().form_row().flex().items_center().w_full().min_h(px(setting_row(0.))).child(names).child(setting_field(field))
}

/// The field of a [`setting_row`]: an [`input_box`] as high as a feature dialog's.
pub fn setting_box(field: Div) -> Div {
    if !floating() {
        return input_box(field);
    }
    field_middle(input_box(field.h(px(setting_height(0.)))))
}

/// The [`input_box`] of a value that is typed or chosen from a list, whose arrow stands in it beside the text.
pub fn combo_box(field: Div) -> Div {
    let field = input_box(field);
    if floating() { field.h(px(setting_height(0.))) } else { field }
}

/// The height of a [`setting_box`].
pub fn setting_height(own: f32) -> f32 {
    if floating() { t().size.control } else { own }
}

/// The push that sets a text of Classic where it was measured; elsewhere it stands in its line's middle.
pub fn nudge(own: f32) -> Pixels {
    px(if floating() { 0. } else { own })
}

/// A field of the kit's in a dialog, with the frame it brings: as high as the dropdowns beside it, its text where theirs
/// starts. Classic's keeps the size it came with.
pub fn kit_field(field: Input) -> Input {
    let t = t();
    if !floating() {
        return field;
    }
    field.h(px(t.size.control)).rounded(px(t.radius.control)).px(px(t.select.left)).text_size(typed_size(0.)).text_color(paint(t.text.primary))
}

/// The kit's field a name in a row or a title turns into while it is typed: as [`crate::rename_box`].
pub fn name_field(field: Input) -> Input {
    let step = &t().size.sm;
    if floating() { field.h(px(step.height)).rounded(px(step.radius)) } else { field }
}

/// The text of a field in a row that is typed in place starts `own` after its line in Classic, else as in every field.
pub fn name_room(field: Input, own: f32) -> Input {
    if floating() { field } else { field.pl(crate::spaced(own)) }
}

/// A [`kit_field`] for a number of three digits, too narrow for the room of the others.
pub fn kit_number(field: Input) -> Input {
    if floating() { kit_field(field).px(typed_side(0.)) } else { field }
}

/// The size of a field's text whose size is typed into the screen.
pub fn typed_size(own: f32) -> gpui_kit::Pixels {
    px(if floating() { t().drawing_dialog.text } else { own })
}

/// [`typed_size`] in a dialog whose other settings are in the size of labels.
pub fn typed_label(own: f32) -> Pixels {
    px(if floating() { t().font.size.label } else { own })
}

/// The size of a page's name that Classic sets at `own` in a field too low for it.
pub fn name_size(own: f32) -> Pixels {
    px(if floating() { t().modal.title } else { own })
}

/// A field's box with its text in the middle; Classic's sits at its top.
pub fn field_middle(field: Div) -> Div {
    if floating() { field.flex().flex_col().justify_center() } else { field }
}

/// The box of a dropdown: the value and the arrow in a row. `height` is a line's in themes that underline it.
pub fn dropdown_box(value: Stateful<Div>, height: f32, focused: bool, open: bool, hover_line: bool) -> Stateful<Div> {
    let t = t();
    let value = value.flex().items_center().w_full();
    match t.field.style {
        FieldStyle::Underlined if open => value.items_end().h(px(height)).border_b(px(t.size.focus_ring)).border_color(paint(t.accent.fill)),
        FieldStyle::Underlined => {
            // The line of its state stands on the grey one.
            let accent = paint(t.accent.fill);
            let state = div().absolute().left_0().right_0().bottom_0().h(px(t.size.border));
            value
                .group("dropdown-box")
                .relative()
                .h(px(height))
                .pt(px(t.space.xxs))
                .pl(px(t.space.sm - t.space.xxs))
                .pr(px(t.space.xs))
                .border_b(px(t.size.border))
                .border_color(paint(t.border.subtle))
                .child(state.when(focused, |d| d.bg(accent)).when(!focused && hover_line, |d| d.group_hover("dropdown-box", move |d| d.bg(accent))))
        }
        FieldStyle::Filled => field_box(value, focused || open, false, true).h(px(t.size.control)).pl(px(t.space.md - t.size.border)).pr(px(t.space.sm)),
    }
}

/// The fill and outline, or the line under it. `marks_hover` is false for one whose line stays as it is under the pointer.
fn field_box(value: Stateful<Div>, focused: bool, error: bool, marks_hover: bool) -> Stateful<Div> {
    let t = t();
    let value = value.relative();
    match t.field.style {
        FieldStyle::Underlined => {
            let accent = paint(t.accent.fill);
            value
                .border_b(px(t.size.border))
                .border_color(if error { paint(t.form.error) } else if focused { accent } else { paint(t.border.subtle) })
                .when(marks_hover && !error, |d| d.hover(move |d| d.border_color(accent)))
                .when(focused && !error, |d| d.child(div().absolute().left_0().right_0().bottom_0().h(px(t.size.border)).bg(accent)))
        }
        FieldStyle::Filled => {
            let (rest, fill) = (field_fill(), if focused { t.surface.panel } else { field_fill() });
            let hover = paint(t.state.hover.over(rest));
            value
                .rounded(px(t.radius.control))
                .border(px(t.size.border))
                .border_color(paint(if error { t.form.error } else if focused { t.border.focus } else { rest }))
                .bg(paint(fill))
                .when(!focused, |d| d.hover(move |d| d.bg(hover)))
        }
    }
}

/// Where a dropdown's search is typed, standing where its value stood.
pub fn dropdown_search(input: impl IntoElement) -> Div {
    let t = t();
    let inset = t.space.sm - t.space.xxs;
    let at = div().flex_1().min_w_0().relative();
    match t.field.style {
        FieldStyle::Underlined => at.ml(px(-inset)).top(px(t.form.selection_gap)).child(input),
        FieldStyle::Filled => at.ml(px(-(t.space.md - t.size.border))).child(input),
    }
}

/// A search box over a list: `row` holds its icon and the [`search_input`].
pub fn search_row(row: Div) -> Div {
    let t = t();
    let row = row.flex().flex_none().items_center().h(px(t.search.height)).mt(px(t.search.top)).mb(px(t.search.bottom)).pl(px(t.search.left)).pr(px(t.search.right)).gap(px(t.search.gap));
    match t.field.style {
        FieldStyle::Underlined => row,
        // As wide as the rows under it.
        FieldStyle::Filled => row.rounded(px(t.radius.control)).bg(paint(t.surface.control)),
    }
}

/// A search box with buttons beside it: `line` holds the [`search_box`] and the buttons.
pub fn search_line(line: Div) -> Div {
    let t = t();
    let line = line.flex().flex_none().items_center().justify_between().joined().mt(px(t.search.top)).mb(px(t.search.bottom)).gap(px(t.search.beside));
    match t.field.style {
        FieldStyle::Underlined => line.pl(px(t.search.left)).pr(px(t.search.right)),
        FieldStyle::Filled => line,
    }
}

/// The search box of a [`search_line`], holding its icon and the [`search_input`].
pub fn search_box(field: Div) -> Div {
    let t = t();
    let field = field.flex().items_center().joined().h(px(t.search.height)).gap(px(t.search.gap));
    let field = if t.search.beside_width > 0. { field.flex_none().w(px(t.search.beside_width)) } else { field.flex_1().min_w_0() };
    match t.field.style {
        FieldStyle::Underlined => field,
        FieldStyle::Filled => field.pl(px(t.search.left)).pr(px(t.search.right)).rounded(px(t.radius.control)).bg(paint(t.surface.control)),
    }
}

/// A small icon button that opens a [`search_box`]: its icon stands where a plain one would, with its fill around it.
pub fn search_sign<E: Styled>(button: E) -> E {
    let size = &t().size;
    if floating() { button.mx(px((size.xs.height - size.sm.height) / 2.)) } else { button }
}

/// A button beside a search box, `on` while what it switches is on.
pub fn search_toggle(cell: Stateful<Div>, on: bool, icon: impl IntoElement) -> Stateful<Div> {
    let t = t();
    let hover = paint(t.state.hover);
    let cell = cell.relative().flex().flex_none().items_center().justify_center().size(px(t.search.height)).cursor_pointer().hover(move |d| d.bg(hover));
    let cell = match t.field.style {
        FieldStyle::Filled => cell.rounded(px(t.radius.control)).when(on, |d| d.bg(paint(t.shell.rail_on))),
        FieldStyle::Underlined => cell.rounded(px(t.radius.small)).when(on, |d| {
            let border = px(t.size.border);
            let edge = div().absolute().top_0().left_0().right_0().h(border).bg(paint(t.search.toggle_edge));
            d.bg(hover).border_l(border).border_r(border).border_color(paint(t.search.toggle_line)).child(edge)
        }),
    };
    cell.child(icon)
}

/// A [`search_toggle`] beside a panel's filter, which Classic draws as `own`.
pub fn filter_toggle(cell: Stateful<Div>, on: bool, icon: impl IntoElement, own: impl FnOnce(Stateful<Div>) -> Stateful<Div>) -> Stateful<Div> {
    if floating() { search_toggle(cell, on, icon) } else { own(cell).child(icon) }
}

/// A panel's filter and the buttons beside it, as far apart as a [`search_line`]'s.
pub fn filter_line<E: Styled>(line: E) -> E {
    if floating() { line.gap(px(t().search.beside)) } else { line }
}

/// A button inside a [`search_box`], at its right.
pub fn search_end(cell: Stateful<Div>) -> Stateful<Div> {
    let t = t();
    let hover = paint(t.state.hover);
    // An sm square as far from the field's end as from its top.
    let (step, near) = (&t.size.sm, (t.search.height - t.size.sm.height) / 2.);
    cell.flex().flex_none().items_center().justify_center().size(px(step.height)).mr(px(near - t.search.right)).rounded(px(step.radius)).cursor_pointer().hover(move |d| d.bg(hover))
}

/// Where the search is typed.
pub fn search_input(input: Div) -> Div {
    let t = t();
    let input = input.flex().flex_1().items_center().relative().h(px(t.search.height)).px(px(t.size.border));
    match t.field.style {
        FieldStyle::Underlined => input.border(px(t.size.border)).border_color(paint(t.border.control)).rounded(px(t.radius.control)),
        // The typed text starts where the names of a list under it do.
        FieldStyle::Filled => input.ml(px(-t.size.border)),
    }
}

/// From a [`search_input`]'s edge to its text, `own` in Classic.
pub fn search_text(own: Pixels) -> Pixels {
    if floating() { px(0.) } else { own }
}

/// The list a dropdown opens.
pub fn dropdown_list() -> Div {
    let t = t();
    div()
        .joined()
        .rounded(px(t.list.radius))
        .bg(paint(t.list.fill))
        .border(px(t.size.border))
        .border_color(paint(t.border.subtle))
        .shadow(layers(&t.list.shadow))
}

/// One row of a [`dropdown_list`]; `at` is where the keyboard or pointer is.
pub fn dropdown_row(row: Stateful<Div>, at: bool) -> Stateful<Div> {
    let t = t();
    apart_down(row, 0.)
        .flex()
        .flex_none()
        .items_center()
        .h(px(t.list.row))
        .mx(px(t.list.side))
        .pl(px(t.list.inset))
        .rounded(px(t.list.row_radius))
        .text_color(paint(if at { t.list.on_text } else { t.list.text }))
        .when(at, |d| d.bg(paint(t.list.on)))
}

/// Whether numbers stand at the right end of their field (beside a name) or at its start (under one).
pub fn numbers_at_end() -> bool {
    !labels_above()
}

/// How a selection field reads: waiting for the next pick, in error, or neither.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Picking {
    No,
    Active,
    Error,
}

/// The group of a [`picks_box`] and the name over it: one click target, so the box lights up for both.
pub const PICKS: &str = "picks-field";

/// The group of a slider: its knob's rim lights up wherever on the slider the pointer is.
pub const SLIDER: &str = "slider";

/// The box of a selection field in a theme whose names stand above, the picks in it as chips.
pub fn picks_box(id: impl Into<ElementId>, picking: Picking, picks: Vec<AnyElement>) -> Stateful<Div> {
    let t = t();
    let empty = picks.is_empty();
    let inner = px(t.space.xxs - t.size.border);
    field(picking == Picking::Active, picking == Picking::Error)
        .joined()
        .row_control()
        .id(id)
        .max_h(px(t.form.max_height / 4.))
        .overflow_y_scroll()
        .when(picking != Picking::Active, |d| d.cursor_pointer())
        .when(!empty, |d| d.items_start().p(inner).child(div().flex().flex_wrap().joined().w_full().min_w_0().gap(px(t.space.xs)).children(picks)))
        .map(|d| crate::answering_with(d, PICKS, picking == Picking::Active))
}

/// `field` under its `name`, which Classic has inside the box.
pub fn named_above(name: &'static str, field: Div) -> Div {
    if floating() { form_field(Some(name.into_any_element()), None, field, Vec::new()) } else { field }
}

/// Beside a pick's name, so that it starts where the text of every other field does.
fn pick_side() -> f32 {
    let t = t();
    t.select.left + t.size.border - t.space.xxs
}

/// A pick in a [`picks_box`]; `wide` ones have a line each, to be put in order.
pub fn pick_chip(chip: Stateful<Div>, wide: bool, error: bool, later: bool) -> Stateful<Div> {
    let t = t();
    let (fill, text) = match (error, later) {
        (true, _) => (t.danger.soft, t.danger.text),
        (false, true) => (t.state.pressed, t.text.faint),
        (false, false) => (t.accent.soft, t.text.selected),
    };
    chip.flex().items_center().joined().min_w_0().max_w_full().when(wide, |d| d.w_full()).h(px(t.size.control_small)).pl(px(pick_side())).rounded(px(t.radius.small)).bg(paint(fill)).text_size(px(t.font.size.body)).text_color(paint(text))
}

/// A chip that only names what was taken, in the look of a [`pick_chip`]; Classic keeps it as it came.
pub fn taken_chip(chip: Div) -> Div {
    if !floating() {
        return chip;
    }
    let t = t();
    chip.h(px(t.size.control_small)).px(px(t.space.sm)).rounded(px(t.radius.small)).bg(paint(t.accent.soft)).text_size(px(t.font.size.body)).text_color(paint(t.text.selected)).shadow(Vec::new())
}

/// The cross that takes a [`pick_chip`] out, to hold the sign: an [`end_button`] of the chip. `room` is what the chip keeps
/// free at its right.
pub fn pick_x(cell: Stateful<Div>, room: impl Into<Pixels>, sign: impl IntoElement) -> Stateful<Div> {
    end_button(cell, t().size.control_small, t().radius.small, room, sign)
}

/// A button at the end of something `high` with corners of `radius`, to hold the sign: the whole square takes the click, and
/// the pointer lights a smaller one 2 px inside it whose corners follow. `room` is what is kept free at its right.
pub fn end_button(cell: Stateful<Div>, high: f32, radius: f32, room: impl Into<Pixels>, sign: impl IntoElement) -> Stateful<Div> {
    let lit = end_shape("end-button", high, radius, paint(t().state.pressed)).debug_selector(|| "end-button-lit".into());
    end_cell(cell, "end-button", high).h(px(high)).mr(-room.into()).child(lit.child(sign))
}

/// The cross that empties a field, to hold the sign: a square from edge to edge at the field's right end takes the click, and
/// the pointer lights a smaller one 2 px inside it whose corners follow the field's. `edge` is the width of the field's line,
/// `room` what the field keeps free at its right.
pub fn field_x(cell: Stateful<Div>, edge: f32, room: f32, sign: impl IntoElement) -> Stateful<Div> {
    let t = t();
    let side = t.size.control - 2. * edge;
    let lit = end_shape("field-x", side, t.radius.control - edge, paint(t.state.hover)).debug_selector(|| "field-x-lit".into());
    end_cell(cell, "field-x", side).h(px(side)).mr(px(-room)).debug_selector(|| "field-x".into()).child(lit.child(sign))
}

/// The button at the end of a list's row, such as its eye, to hold the sign: a cell as high as the row at the end of its
/// fill takes the click, and the pointer lights a square 2 px inside the fill whose corners follow the fill's. `room` is what
/// the row keeps free at its right, `own` what Classic keeps between the bare sign and that.
pub fn row_end(cell: Stateful<Div>, own: impl Into<Pixels>, room: impl Into<Pixels>, sign: impl IntoElement) -> Stateful<Div> {
    if !floating() {
        return cell.mr(own.into()).child(sign);
    }
    let (t, room) = (t(), room.into());
    let side = t.size.row - 2. * f32::from(crate::apart(0.));
    let lit = end_shape("row-end", side, t.row.radius, paint(t.state.pressed)).debug_selector(|| "row-end-lit".into());
    end_cell(cell, "row-end", side).h(px(t.size.row)).mr(-room).child(lit.child(sign))
}

/// A button in the line that heads a table or a group, to hold the sign: a [`row_end`], `own` square in Classic. `room` is
/// what lies between it and the next one or the line's end.
pub fn head_button(cell: Stateful<Div>, own: f32, room: impl Into<Pixels>, sign: impl IntoElement) -> Stateful<Div> {
    if floating() { row_end(cell, px(0.), room, sign) } else { cell.size(px(own)).flex().items_center().justify_center().cursor_pointer().child(sign) }
}

/// The button at the end of a field one types in that opens what helps to fill it, to hold the sign: a [`field_x`] that
/// stays. `own` is the room at its right in Classic, where it is bare.
pub fn field_end(cell: Stateful<Div>, own: f32, sign: impl IntoElement) -> Stateful<Div> {
    if floating() { field_x(cell, t().size.border, 0., sign) } else { cell.pr(px(own)).child(sign) }
}

/// The arrow at the start of a table's title that folds the table, to hold the sign: a [`row_end`] at the other end. `room` is
/// what the title keeps free at its left; Classic's bare sign is `own` wide.
pub fn title_fold(cell: Stateful<Div>, own: impl Into<Pixels>, room: impl Into<Pixels>, sign: impl IntoElement) -> Stateful<Div> {
    if !floating() {
        return cell.w(own.into()).cursor_pointer().child(sign);
    }
    let t = t();
    let side = t.size.row - 2. * f32::from(crate::apart(0.));
    end_cell(cell, "fold", side).h(px(t.size.row)).ml(-room.into()).child(fold_shape(side, t.row.radius).child(sign))
}

/// The arrow at the start of an entry of a field that folds what the entry holds, to hold the sign: a small button that starts
/// where the entry does. `room` is what the entry keeps free at its left; Classic's bare sign stands in a square of `own`.
pub fn entry_fold(cell: Stateful<Div>, own: f32, room: impl Into<Pixels>, sign: impl IntoElement) -> Stateful<Div> {
    let t = t();
    if !floating() {
        return cell.size(px(own)).flex_none().flex().items_center().justify_center().cursor_pointer().child(sign);
    }
    let high = t.size.control_small;
    end_cell(cell, "fold", high).h(px(high)).ml(-room.into()).child(fold_shape(high, t.radius.small).child(sign))
}

/// The arrow before a row's name that folds what is under the row, to hold the sign, bare in Classic: a cell as high as the
/// row in the tree's column of arrows takes the click, and the pointer lights a small square in it.
pub fn row_fold<E: Styled + InteractiveElement + ParentElement>(cell: E, sign: impl IntoElement) -> E {
    if !floating() {
        return cell.child(sign);
    }
    let step = &t().size.xs;
    let hover = paint(t().state.pressed);
    let lit = div().flex().items_center().justify_center().size(px(step.height)).rounded(px(step.radius)).group_hover("fold", move |d| d.bg(hover)).debug_selector(|| "fold-lit".into());
    cell.w(px(step.height)).h_full().flex().flex_none().items_center().justify_center().cursor_pointer().group("fold").child(lit.child(sign))
}

/// A [`row_fold`] in the line of a field's name: the line keeps its height.
pub fn name_fold<E: Styled + InteractiveElement + ParentElement>(cell: E, sign: impl IntoElement) -> E {
    if !floating() {
        return cell.child(sign);
    }
    let high = t().size.xs.height;
    let cell = row_fold(cell, sign).h(px(high));
    match t().field.label {
        FieldLabel::Inline => cell,
        FieldLabel::Stacked => cell.my(px((label_line() - high) / 2.)),
    }
}

fn fold_shape(side: f32, radius: f32) -> Div {
    end_shape("fold", side, radius, paint(t().state.pressed)).debug_selector(|| "fold-lit".into())
}

fn end_cell(cell: Stateful<Div>, group: &'static str, wide: f32) -> Stateful<Div> {
    // Its least width instead of `flex_none`: taffy takes a stiff item with a negative margin for 0 wide in a box that fits it.
    cell.group(group).flex().flex_shrink_1().items_center().justify_center().w(px(wide)).min_w(px(wide)).cursor_pointer()
}

/// What the pointer lights in an [`end_cell`]: 2 px inside a shape `side` high with corners of `radius`, never sharper than
/// a shape of its size.
fn end_shape(group: &'static str, side: f32, radius: f32, hover: Hsla) -> Div {
    let inset = t().space.xxs;
    let least = if side > t().size.control_small { t().radius.small } else { t().size.xs.radius };
    div().flex().items_center().justify_center().size(px(side - 2. * inset)).rounded(px((radius - inset).max(least))).group_hover(group, move |d| d.bg(hover))
}

/// A field that had no height of its own, on the scale in the new look.
pub fn field_step<E: Styled>(field: E) -> E {
    if floating() { field.h(px(t().size.control)) } else { field }
}

/// An icon that opens something from the end of a table's cell, to hold the sign, bare in Classic: as high as the cell between
/// its lines. `room` is what the cell keeps free at its right.
pub fn cell_icon(cell: Stateful<Div>, room: impl Into<Pixels>, sign: impl IntoElement) -> Stateful<Div> {
    let t = t();
    if floating() { end_button(cell, t.size.row - 2. * t.size.border, t.radius.control, room, sign) } else { cell.child(sign) }
}

/// An icon that is a button at the end of the line of a field's name, to hold the sign, bare in Classic: a small button that
/// reaches down to the field.
pub fn line_icon(cell: Stateful<Div>, sign: impl IntoElement) -> Stateful<Div> {
    let step = &t().size.sm;
    if floating() { beside_name(end_button(cell, step.height, step.radius, px(0.), sign), step.height) } else { cell.child(sign) }
}

/// An icon that is a button in a row or a chip, beside the words it is about, to hold the sign, bare in Classic.
pub fn chip_icon(cell: Stateful<Div>, sign: impl IntoElement) -> Stateful<Div> {
    if floating() { pick_x(cell, px(0.), sign) } else { cell.child(sign) }
}

/// The cross that takes a line out of a list: a typed "×" in Classic, else an [`end_button`]. `room` is what the line
/// keeps free at its right.
pub fn take_out(cell: Stateful<Div>, room: impl Into<Pixels>) -> Stateful<Div> {
    if !floating() {
        return cell.child("×");
    }
    let t = t();
    pick_x(cell.px(px(0.)), room, glyph(Glyph::Close, t.size.xs.icon, paint(t.text.faint)))
}

/// The cross of [`take_out`] after a pick that is changed by picking again: a sign, not a button.
pub fn take_sign(cell: Div) -> Div {
    if !floating() {
        return cell.child("×");
    }
    let t = t();
    let cell = cell.flex_none().w(px(t.size.xs.height)).h_full().px(px(0.)).flex().items_center().justify_center();
    cell.child(glyph(Glyph::Close, t.size.xs.icon, paint(t.text.faint)))
}

/// A box like [`picks_box`] around what was found, a list of lines.
pub fn found_box(lines: Vec<AnyElement>) -> Div {
    let t = t();
    let inner = px(t.space.xs - t.size.border);
    div()
        .flex()
        .flex_col()
        .min_h(px(t.size.control))
        .p(inner)
        .rounded(px(t.radius.control))
        .border(px(t.size.border))
        .border_color(gpui_kit::transparent_black())
        .bg(paint(t.surface.control))
        .children(lines)
}

/// A button `height` high at the end of the line of a field's name that stands above the field; elsewhere it keeps its
/// own place.
pub fn beside_name<E: Styled>(button: E, height: f32) -> E {
    match t().field.label {
        FieldLabel::Inline => button,
        FieldLabel::Stacked => button.top(px((label_line() - height) / 2.)).right_0(),
    }
}

/// The box around a list of settings that repeat, such as a pattern's directions. `picks` while its own field takes the
/// next pick, `focused` also while one inside it does.
pub fn group_box<E: Styled>(group: E, picks: bool, focused: bool, error: bool) -> E {
    let t = t();
    let filled = t.field.style == FieldStyle::Filled;
    let (outline, fill) = if error {
        (t.form.error, if picks { t.field.picking } else { t.danger.soft })
    } else if focused {
        (if filled { t.border.focus } else { t.accent.fill }, if picks { t.field.picking } else { t.surface.panel })
    } else {
        (t.border.subtle, t.surface.panel)
    };
    group.rounded(px(if filled { t.radius.control } else { t.radius.small })).border(px(t.size.border)).border_color(paint(outline)).bg(paint(fill))
}

/// The [`group_box`] around a list whose "Add …" goes from side to side, `own` px around them in Classic: its corner is the
/// button's and the room between them.
pub fn list_box(list: Div, own: f32, error: bool) -> Div {
    let list = group_box(list, false, false, error);
    if !floating() {
        return list.p(spaced(own));
    }
    let t = t();
    round_list(list.p(px(t.space.xs - t.size.border)))
}

/// The corner of a box whose items stand `space.xs` from its edge, and its name for the size tests.
pub(crate) fn round_list(list: Div) -> Div {
    let t = t();
    list.rounded(px(t.radius.control + t.space.xs)).debug_selector(|| {
        static BOXES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        format!("list-box-{}", BOXES.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    })
}

/// A button as wide as the settings it stands among, such as "Add direction".
pub fn wide_button(button: Stateful<Div>) -> Stateful<Div> {
    let t = t();
    let hover = paint(t.button.secondary_hover.over(button_fill()));
    button
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .mt(if floating() { px(t.form.gap) - between(4.) } else { px(0.) })
        .h(px(t.search.height))
        .rounded(px(t.radius.control))
        .border(px(t.size.border))
        .border_color(paint(t.button.outline))
        .bg(paint(button_fill()))
        .hover(move |d| d.bg(hover))
        .cursor_pointer()
        .text_size(px(t.font.size.body))
        .text_color(paint(t.text.primary))
}

/// A small button beside a field. `underlined` ones get a line under them while hovered, in themes that have it.
pub fn side_button(button: Stateful<Div>, on: bool, underlined: bool) -> Stateful<Div> {
    let look = &t().form.side;
    let (fill, hover, under) = (paint(look.on), paint(look.hover), paint(look.line));
    let radius = if underlined && look.line.a > 0. { 0. } else { look.radius };
    button
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(look.size))
        .rounded(px(radius))
        .when(on, |d| d.bg(fill))
        .hover(move |d| {
            let d = d.bg(hover);
            if underlined { d.shadow(vec![BoxShadow { color: under, offset: point(px(0.), px(-1.)), blur_radius: px(0.), spread_radius: px(0.), inset: true }]) } else { d }
        })
}

/// What stands under the settings: the preview slider, buttons, help.
/// `own` is the room Classic keeps above it; the new look keeps the dialog's side margin below it.
pub fn form_foot(own: f32) -> Div {
    let look = &t().form.foot;
    let foot = line(look.gap).row_break().joined().flex_none().h(px(look.height)).pl(px(look.left)).pr(px(look.right));
    if crate::floating() { foot.pt(px(t().space.xs)).pb(px(look.left)) } else { foot.pt(px(own)) }
}

/// A card's last line, which holds only its help: as far from the card's edge as the buttons above it, `own` in Classic.
/// `inside`: the card already leaves its room beside and below its rows ([`narrow_form`]).
pub fn help_foot(own: f32, inside: bool) -> Div {
    let foot = div().row_break().flex().flex_none().justify_end();
    if !floating() {
        return foot.items_center().h(px(22.)).pr(px(own));
    }
    let look = &t().form;
    let (right, below) = if inside { (0., look.pad - look.bottom) } else { (look.pad, look.pad) };
    foot.items_start().h(px(t().size.md.height + below)).pr(px(right))
}

/// The [`help_foot`] of a [`padded`] dialog whose rows keep `pad` px beside themselves in Classic: its "?" stands under the
/// dialog's ✕.
pub fn padded_help(own: f32, pad: f32) -> Div {
    let foot = help_foot(own, false);
    if floating() { foot.pr(px(pad)) } else { foot }
}

/// How high a card is that holds a [`form_header`], a list `list` high and its [`help_foot`].
pub fn list_card_height(list: f32) -> f32 {
    if !floating() {
        return 29. + list + 28.;
    }
    let t = t();
    t.form.header.height + list + f32::from(crate::spaced(10.)) + t.size.md.height + t.form.pad
}

/// A button in the [`form_foot`] that is only an icon: as high as the fields above it, its right edge in line with theirs;
/// `own` square in Classic.
pub fn foot_icon<E: Styled>(button: E, own: f32) -> E {
    if !floating() {
        return button.size(px(own));
    }
    let step = &t().size.md;
    button.flex().flex_none().items_center().justify_center().size(px(step.height)).rounded(px(step.radius))
}

/// The small button beside a dialog's slider; `on` while it holds.
pub fn foot_button(button: Stateful<Div>, on: bool) -> Stateful<Div> {
    let look = &t().form.foot.button;
    let lit = paint(look.on);
    button
        .flex_none()
        .w(px(look.width))
        .h(px(look.height))
        .rounded(px(look.radius))
        .border(px(t().size.border))
        .border_color(paint(look.line))
        .bg(if on { lit } else { paint(look.fill) })
        .hover(move |s| s.bg(lit))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(t().font.size.label))
        .font_weight(FontWeight(look.weight))
        .text_color(paint(look.text))
}

/// A slider's track and knob, `at` (0 to 1) of the way along `width`; `still` while it can't be moved.
pub fn slider(at: f32, width: f32, still: bool) -> [Div; 3] {
    let look = &t().form.foot;
    let room = slider_height();
    let track = || div().absolute().top(px((room - look.track_height) / 2.)).left_0().h(px(look.track_height)).rounded(px(look.track_radius));
    let knob = div()
        .absolute()
        .top(px((room - look.knob_size) / 2.))
        .left(px(at * width - look.knob_size / 2.))
        .size(px(look.knob_size))
        .rounded_full()
        .bg(paint(if still { look.knob_off } else { look.knob }))
        .border(px(t().size.border))
        .border_color(paint(if still { look.track_off } else { look.rim }))
        .shadow(layers(if still { &look.knob_shadow_off } else { &look.knob_shadow }))
        .when(floating() && !still, lit_rim);
    [
        track().w(px(width)).bg(paint(if still { look.track_off } else { look.track })),
        track().w(px(at * width)).bg(paint(if still { look.track_off } else { look.track_on })),
        knob,
    ]
}

/// The rim of a slider's knob under the pointer.
fn lit_rim(knob: Div) -> Div {
    let lit = paint(t().form.foot.track_on);
    knob.group_hover(SLIDER, move |d| d.border_color(lit))
}

/// The line of a screen's own slider, filled up to `at` (0 to 1); its middle is `middle` below the slider's top.
pub fn page_track(track: Div, at: f32, middle: f32) -> Div {
    if !floating() {
        return track;
    }
    let look = &t().form.foot;
    let round = px(look.track_radius);
    track
        .top(px(middle - look.track_height / 2.))
        .h(px(look.track_height))
        .rounded(round)
        .bg(paint(look.track))
        .child(div().h_full().w(relative(at)).rounded(round).bg(paint(look.track_on)))
}

/// The knob of a screen's own slider, whose left edge is where the slider stands.
pub fn page_knob(knob: Div, middle: f32) -> Div {
    if !floating() {
        return knob;
    }
    let look = &t().form.foot;
    knob.top(px(middle - look.knob_size / 2.))
        .ml(px(-look.knob_size / 2.))
        .size(px(look.knob_size))
        .bg(paint(look.knob))
        .border(px(t().size.border))
        .border_color(paint(look.rim))
        .shadow(layers(&look.knob_shadow))
        .map(lit_rim)
}

/// The track a [`page_knob`] moves on: as wide as the texts around it, the knob never past them at either end.
pub fn knob_track<E: Styled>(track: E) -> E {
    if floating() { track.w_auto().mx(px(t().form.foot.knob_size / 2.)) } else { track }
}

/// A slider's track in a row that keeps `left` and `right` px beside its own settings: its knob ends where they do.
/// Classic's keeps the room it came with.
pub fn knob_between<E: Styled>(track: E, left: f32, right: f32) -> E {
    let knob = t().form.foot.knob_size / 2.;
    if floating() { track.ml(px(left + knob)).mr(px(right + knob)) } else { track }
}

/// The height a [`slider`] takes.
pub fn slider_height() -> f32 {
    t().form.foot.knob_size + 2.
}
